busy = «{ -local-ai-engine }» tiene demasiado que hacer en este momento.
    .help = Vuelve a intentarlo en un momento.
could_not_start = «{ -local-ai-engine }» no puede iniciarse.
    .help = Se volverá a intentar automáticamente. Si eso no ayuda, deja que { -cortexkit } se revise a sí mismo.
data_from_newer_version = Una versión más reciente de «{ -local-ai-engine }» ya ha modificado sus datos y la versión en uso no puede iniciarse.
    .help = Actualiza { -cortexkit }.
data_in_use = «{ -local-ai-engine }» no puede iniciarse porque otro programa está usando sus datos.
    .help = Se volverá a intentar automáticamente. Si sigue así, reinicia el equipo.
data_replaced = La base de datos de «{ -local-ai-engine }» estaba dañada y se ha reemplazado.
    .help = Tus modelos descargados se han vuelto a encontrar. Tienes que volver a iniciar lo que aún estaba en marcha, como una descarga. Si vuelve a pasar, haz que revisen el disco.
data_unusable = «{ -local-ai-engine }» no puede iniciarse porque no se puede usar su base de datos.
    .help = Comprueba que tu cuenta de usuario pueda modificar los archivos de { -cortexkit } y que el disco funcione. Se volverá a intentar automáticamente.
disk_full = «{ -local-ai-engine }» no puede iniciarse porque el disco está lleno.
    .help = Libera espacio. Después se iniciará automáticamente.
download_certificate_refused = { $computer ->
        [here] Este equipo no confía en el certificado que recibió al intentar descargar { $model }.
        [unnamed] Ese equipo no confía en el certificado que recibió al intentar descargar { $model }.
       *[other] { $computer } no confía en el certificado que recibió al intentar descargar { $model }.
    }
    .help = Puede deberse a la red de una empresa. Pregúntale a quien administra tu red o descarga el modelo en otra.
download_damaged = Un archivo de { $model } llegó dañado y se eliminó.
    .help = Vuelve a iniciar la descarga. Lo que llegó completo se conserva.
download_interrupted = La descarga de { $model } se interrumpió porque «{ -local-ai-engine }» se reinició.
    .help = Vuelve a iniciarla. Continuará donde se quedó.
download_lost_connection = La descarga de { $model } se detuvo porque la conexión a internet fallaba una y otra vez.
    .help = Vuelve a iniciarla cuando la conexión sea mejor. Continuará donde se quedó.
download_refused = { $status ->
        [missing] El sitio que ofrece { $model } rechazó la descarga.
       *[other] El sitio que ofrece { $model } rechazó la descarga ({ $status }).
    }
    .help = Vuelve a intentar la descarga más tarde. Continuará donde se quedó.
engine_part_missing = { $computer ->
        [here] En este equipo falta una parte de «{ -local-ai-engine }», así que algunos modelos, o todos, no pueden funcionar.
        [unnamed] En ese equipo falta una parte de «{ -local-ai-engine }», así que algunos modelos, o todos, no pueden funcionar.
       *[other] En { $computer } falta una parte de «{ -local-ai-engine }», así que algunos modelos, o todos, no pueden funcionar.
    }
    .help = Deja que { -cortexkit } instale la parte que falta.
gpu_check_failed = El controlador gráfico no respondió, así que «{ -local-ai-engine }» no puede usar la tarjeta gráfica.
    .help = Reinicia el equipo. Si vuelve a pasar, actualiza el controlador gráfico.
gpu_driver_old = El controlador de NVIDIA es demasiado antiguo para «{ -local-ai-engine }».
    .help = Actualízalo a la versión { $needed } o a una más reciente.
gpu_restart_needed = El controlador de NVIDIA se actualizó, pero el equipo no se ha reiniciado desde entonces.
    .help = Reinicia el equipo.
memory_full = { $model ->
        [missing] { $memory ->
                [missing] No queda memoria para el modelo en este momento.
                [graphics] En la tarjeta gráfica no hay sitio para el modelo en este momento.
                [computer] { $computer ->
                        [here] En este equipo no queda memoria para el modelo en este momento.
                        [unnamed] En ese equipo no queda memoria para el modelo en este momento.
                       *[other] En { $computer } no queda memoria para el modelo en este momento.
                    }
               *[other] No queda memoria para el modelo en este momento.
            }
       *[other] { $memory ->
                [missing] No queda memoria para { $model } en este momento.
                [graphics] En la tarjeta gráfica no hay sitio para { $model } en este momento.
                [computer] { $computer ->
                        [here] En este equipo no queda memoria para { $model } en este momento.
                        [unnamed] En ese equipo no queda memoria para { $model } en este momento.
                       *[other] En { $computer } no queda memoria para { $model } en este momento.
                    }
               *[other] No queda memoria para { $model } en este momento.
            }
    }
    .help = Cierra un programa que use mucha memoria, como un juego, y vuelve a intentarlo.
model_check_failed = { $computer ->
        [here] { $model } dio resultados incorrectos en una prueba en este equipo, así que aquí no se usa.
        [unnamed] { $model } dio resultados incorrectos en una prueba en ese equipo, así que allí no se usa.
       *[other] { $model } dio resultados incorrectos en una prueba en { $computer }, así que allí no se usa.
    }
    .help = Quita el modelo y vuelve a descargarlo. Si eso no ayuda, elige otro.
model_downloading = { $model } aún se está descargando.
model_getting_ready = { $model ->
        [missing] El modelo aún se está preparando.
       *[other] { $model } aún se está preparando.
    }
    .help = { $left ->
        [missing] Vuelve a intentarlo en un momento.
       *[other] Tardará aproximadamente { $left } más. Después, vuelve a intentarlo.
    }
model_in_use = { $model } se está usando en este momento.
    .help = Vuelve a intentarlo cuando termine el trabajo con el modelo.
model_not_downloaded = { $computer ->
        [here] { $model } aún no está en este equipo.
        [unnamed] { $model } aún no está en ese equipo.
       *[other] { $model } aún no está en { $computer }.
    }
    .help = Descarga primero el modelo.
model_paused = Los modelos del Neural Engine están en pausa. Fin de la pausa: { $until }.
    .help = La pausa terminará automáticamente.
model_resting = { $model ->
        [missing] El modelo falló dos veces seguidas y ahora está en pausa.
       *[other] { $model } falló dos veces seguidas y ahora está en pausa.
    }
    .help = { $until ->
        [missing] Podrás volver a usarlo después de diez minutos.
       *[other] El modelo podrá volver a usarse. Disponible de nuevo a partir de: { $until }.
    }
model_too_big = { $memory ->
        [missing] { $model } necesita más memoria de la que hay.
        [graphics] { $model } necesita más memoria de la que tiene la tarjeta gráfica.
        [computer] { $computer ->
                [here] { $model } necesita más memoria de la que tiene este equipo.
                [unnamed] { $model } necesita más memoria de la que tiene ese equipo.
               *[other] { $model } necesita más memoria de la que tiene { $computer }.
            }
       *[other] { $model } necesita más memoria de la que hay.
    }
    .help = Elige un modelo más pequeño.
model_unknown = «{ -local-ai-engine }» no conoce ningún modelo llamado { $asked_for }.
    .help = Elige otro.
models_folder_unusable = «{ -local-ai-engine }» no puede iniciarse porque no se puede usar la carpeta de sus modelos.
    .help = Comprueba que la unidad esté conectada y que tu cuenta de usuario pueda modificar la carpeta. Se volverá a intentar automáticamente.
no_model_for_task = { $task ->
        [ranking] { $computer ->
                [here] En este equipo aún no hay ningún modelo que ordene los resultados de búsqueda.
                [unnamed] En ese equipo aún no hay ningún modelo que ordene los resultados de búsqueda.
               *[other] En { $computer } aún no hay ningún modelo que ordene los resultados de búsqueda.
            }
        [search] { $computer ->
                [here] En este equipo aún no hay ningún modelo para buscar por significado.
                [unnamed] En ese equipo aún no hay ningún modelo para buscar por significado.
               *[other] En { $computer } aún no hay ningún modelo para buscar por significado.
            }
       *[other] { $computer ->
                [here] En este equipo aún no hay ningún modelo para esto.
                [unnamed] En ese equipo aún no hay ningún modelo para esto.
               *[other] En { $computer } aún no hay ningún modelo para esto.
            }
    }
    .help = Descarga uno primero.
no_room_for_model = No hay suficiente espacio en el disco para { $model }.
    .help = { $needed ->
        [missing] Libera espacio y vuelve a intentarlo.
       *[other] { $free ->
                [missing] Hacen falta { $needed }. Libera espacio y vuelve a intentarlo.
               *[other] Hacen falta { $needed } y quedan { $free }. Libera espacio y vuelve a intentarlo.
            }
    }
no_usable_gpu = { $computer ->
        [here] Este equipo no tiene ninguna tarjeta gráfica que «{ -local-ai-engine }» pueda usar.
        [unnamed] Ese equipo no tiene ninguna tarjeta gráfica que «{ -local-ai-engine }» pueda usar.
       *[other] { $computer } no tiene ninguna tarjeta gráfica que «{ -local-ai-engine }» pueda usar.
    }
    .help = Si tiene una de NVIDIA, AMD o Intel, instala su controlador más reciente. Si no, elige un modelo en línea.
recordings_folder_unusable = «{ -local-ai-engine }» no puede iniciarse porque no se puede usar su carpeta de grabaciones.
    .help = Comprueba que tu cuenta de usuario pueda modificar los archivos de { -cortexkit } y que el disco funcione. Se volverá a intentar automáticamente.
text_too_long = Este texto es demasiado largo para el modelo.
    .help = Usa uno más corto.
took_too_long = «{ -local-ai-engine }» no respondió a tiempo.
    .help = Vuelve a intentarlo. Va más rápido cuando el equipo tiene menos que hacer.
work_crashed = El modelo falló mientras trabajaba en esto.
    .help = Vuelve a intentarlo. Si falla siempre, la causa es este texto o esta grabación.
work_interrupted = «{ -local-ai-engine }» se reinició antes de que esto terminara.
    .help = Vuelve a iniciar lo que habías pedido.
