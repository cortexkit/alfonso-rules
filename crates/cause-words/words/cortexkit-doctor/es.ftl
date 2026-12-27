not_checked_elsewhere = { $module ->
        [missing] La base de datos de una parte de { -cortexkit } está en otra carpeta, así que no se ha revisado.
       *[other] La base de datos de «{ $module }» está en otra carpeta, así que no se ha revisado.
    }
    .help = Detén { -cortexkit }, vuelve a poner la base de datos en la carpeta de esa parte e inicia { -cortexkit } de nuevo. Hasta entonces, { -cortexkit } no puede revisarla y se detendrá cualquier actualización que necesite guardar antes una copia de la base de datos.
not_checked_in_use = { $module ->
        [missing] La base de datos de una parte de { -cortexkit } estaba en uso, así que no se ha revisado.
       *[other] La base de datos de «{ $module }» estaba en uso, así que no se ha revisado.
    }
    .help = Es normal mientras esa parte está en marcha. Para revisar la base de datos, { -cortexkit } tiene que detener esa parte durante un tiempo. Antes te pregunta.
not_checked_maybe_in_use = { $module ->
        [missing] Es posible que la base de datos de una parte de { -cortexkit } esté en uso, así que no se ha revisado.
       *[other] Es posible que la base de datos de «{ $module }» esté en uso, así que no se ha revisado.
    }
    .help = Para revisar la base de datos, { -cortexkit } tiene que detener esa parte durante un tiempo. Antes te pregunta.
not_checked_needs_start = { $module ->
        [missing] La base de datos de una parte de { -cortexkit } solo se puede revisar después de que esa parte se inicie una vez más.
       *[other] La base de datos de «{ $module }» solo se puede revisar después de que «{ $module }» se inicie una vez más.
    }
    .help = Inicia esa parte. Después, para revisar la base de datos, { -cortexkit } tiene que detenerla durante un tiempo. Antes te pregunta.
not_checked_network_disk = { $module ->
        [missing] La base de datos de una parte de { -cortexkit } está en un disco de red, así que no se puede revisar.
       *[other] La base de datos de «{ $module }» está en un disco de red, así que no se puede revisar.
    }
    .help = { $computer ->
        [here] La carpeta de { -cortexkit } debería estar en un disco de este mismo equipo.
        [unnamed] La carpeta de { -cortexkit } debería estar en un disco de ese mismo equipo.
       *[other] La carpeta de { -cortexkit } debería estar en un disco propio de { $computer }.
    }
not_checked_unreadable = { $module ->
        [missing] No se ha podido revisar la base de datos de una parte de { -cortexkit }. Eso no significa que tenga algún problema.
       *[other] No se ha podido revisar la base de datos de «{ $module }». Eso no significa que tenga algún problema.
    }
    .help = Deja que { -cortexkit } se revise a sí mismo otra vez. Si eso no ayuda, envía un informe de diagnóstico para que se pueda encontrar la causa.
