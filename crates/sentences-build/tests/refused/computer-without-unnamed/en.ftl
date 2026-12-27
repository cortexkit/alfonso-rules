sample = { $place ->
        [here] Start it on this computer.
       *[other] Start it on { $place }.
    }
    .help = { $computer ->
        [unnamed] A computer waits.
       *[other] { $computer } waits.
    }
