sample = change { $total } settings
    .alone = { $total ->
        [one] Change one setting?
       *[other] Change { $total } settings?
    }
