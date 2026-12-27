answered_slowly = { $fonso } tardó { $took } en responder en { $project }. { $project } es grande.
backup_away = { $computer ->
        [unnamed] No se puede conectar con uno de tus equipos.
       *[other] No se puede conectar con { $computer }.
    }
    .help = { $since ->
        [missing] Enciéndelo.
       *[other] Enciéndelo. Última conexión: { DAY($since) }, { $since }.
    }
files_changed = { $files ->
        [one] { $files } ha cambiado.
       *[other] { $files } han cambiado.
    }
no_space = Al disco le quedan { $free } y se necesitan { $needed }.
    .help = Libera espacio.
refused = { $why ->
        [missing] { $company } se negó: «{ $said }»
        [too_long] El texto es demasiado largo para { $model }. { $company } dice: «{ $said }»
        [too_many] Hubo demasiadas peticiones para { $model }. { $company } dice: «{ $said }»
       *[other] { $company } se negó a usar { $model }: «{ $said }»
    }
spent = El límite de { $amount } está agotado.
    .help = Se renueva en { LEFT($ends) }.
    .short = Límite agotado
two_keys_stored = { $count ->
        [missing] Hay varias claves guardadas para { $provider }
        [2] Hay dos claves guardadas para { $provider }
        [one] Hay una clave de más guardada para { $provider }
        [many] Hay { $count } de claves guardadas para { $provider }
       *[other] Hay { $count } claves guardadas para { $provider }
    }, y «{ $module }» no sabe de quién es cada una.
    .help = Quita la que no uses.
    .short = Varias claves, un proveedor
wrong_setting = { $program } no conoce un ajuste de { $file }.
    .help = Deja que CortexKit busque qué falla.
