sample = { $place ->
        [here] Starte es auf diesem Computer.
       *[other] Starte es auf { $place }.
    }
    .help = { $computer ->
        [unnamed] Ein Computer wartet.
       *[other] { $computer } wartet.
    }
