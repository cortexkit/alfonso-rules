sample = { $computer ->
    [unnamed] A computer is off.
   *[other] { $computer } is off.
}{ $provider ->
    [unnamed] Somebody
   *[other] { $provider }
}
