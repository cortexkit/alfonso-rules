sample = { $place ->
        [here] Bu bilgisayarda başlatın.
       *[other] { $place } bilgisayarında başlatın.
    }
    .help = { $computer ->
       *[other] { $computer } bekliyor.
    }
