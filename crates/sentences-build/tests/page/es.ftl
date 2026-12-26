keys-saved = { $count ->
        [one] Hay { $count } clave
        [many] Hay { $count } de claves
       *[other] Hay { $count } claves
    } de { $provider }.
    .short = Claves
