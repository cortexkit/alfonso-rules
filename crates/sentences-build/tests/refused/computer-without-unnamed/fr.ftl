sample = { $place ->
        [here] Lancez-le sur cet ordinateur.
       *[other] Lancez-le sur { $place }.
    }
    .help = { $computer ->
        [unnamed] Un ordinateur attend.
       *[other] { $computer } attend.
    }
