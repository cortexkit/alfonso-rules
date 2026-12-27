sample = { $count ->
    [missing] die Einstellungen zu ändern
   *[other] { $count } Einstellungen zu ändern
}
    .alone = Einstellungen ändern?
