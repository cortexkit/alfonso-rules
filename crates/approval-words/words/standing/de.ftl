settings_waits = { $home ->
    [unnamed] Der Computer stellt einmal eine Frage zu { WORDS($device, -this-device-dative) }
   *[other] { $home } stellt einmal eine Frage zu { WORDS($device, -this-device-dative) }
}
settings_waits_then = { $home ->
    [unnamed] Antworte hier und erlaube dann auf dem Computer Genehmigungen von { WORDS($device, -this-device-dative) }. Erst dann gilt deine Antwort.
   *[other] Antworte hier und erlaube dann auf { $home } Genehmigungen von { WORDS($device, -this-device-dative) }. Erst dann gilt deine Antwort.
}
settings_not_listed = { $home ->
    [unnamed] Mit { WORDS($device, -this-device-dative) } kannst du auf dem Computer nicht genehmigen
   *[other] Mit { WORDS($device, -this-device-dative) } kannst du auf { $home } nicht genehmigen
}
settings_not_listed_there = { $home ->
    [unnamed] Der Computer nimmt keine Antworten von { WORDS($device, -this-device-dative) } an. Genehmige diese Änderung direkt auf dem Computer oder nimm sie dort zurück.
   *[other] { $home } nimmt keine Antworten von { WORDS($device, -this-device-dative) } an. Genehmige diese Änderung direkt auf { $home } oder nimm sie dort zurück.
}
settings_open_computer = { $home ->
    [unnamed] { WORDS($device, -this-device-first) } auf dem Computer
   *[other] { WORDS($device, -this-device-first) } auf { $home }
}
verify_there = { $home ->
    [unnamed] Bestätige das auf dem Computer
   *[other] Bestätige das auf { $home }
}
verify_waits = { $home ->
    [unnamed] Der Computer hat Genehmigungen von { WORDS($device, -this-device-dative) } noch nicht erlaubt. Deshalb gilt ein Ja von hier nicht.
   *[other] { $home } hat Genehmigungen von { WORDS($device, -this-device-dative) } noch nicht erlaubt. Deshalb gilt ein Ja von hier nicht.
}
verify_not_listed = { $home ->
    [unnamed] Der Computer nimmt keine Genehmigungen von { WORDS($device, -this-device-dative) } an. Deshalb gilt ein Ja von hier nicht.
   *[other] { $home } nimmt keine Genehmigungen von { WORDS($device, -this-device-dative) } an. Deshalb gilt ein Ja von hier nicht.
}
computer_not_listed = { $home ->
    [unnamed] Der Computer nimmt keine Genehmigungen von { WORDS($device, -this-device-dative) } an
   *[other] { $home } nimmt keine Genehmigungen von { WORDS($device, -this-device-dative) } an
}
computer_not_listed_then = { $home ->
    [unnamed] Änderungen an Einstellungen und Anfragen mit „Bestätige, dass du es bist“ bestätigst du direkt auf dem Computer. Wenn du erneut fragst, stellt der Computer die Frage noch einmal, sobald { WORDS($device, -this-device) } das nächste Mal etwas genehmigt hat.
   *[other] Änderungen an Einstellungen und Anfragen mit „Bestätige, dass du es bist“ bestätigst du direkt auf { $home }. Wenn du erneut fragst, stellt { $home } die Frage noch einmal, sobald { WORDS($device, -this-device) } das nächste Mal etwas genehmigt hat.
}
ask_again = Erneut fragen
ask_again_refused = { $home ->
    [unnamed] Das hat nicht geklappt. Auf dem Computer hat sich nichts geändert.
   *[other] Das hat nicht geklappt. Auf { $home } hat sich nichts geändert.
}
ask_again_unknown = Ob es geklappt hat, ist nicht bekannt.

vault_waits = { $home ->
    [unnamed] Du kannst die Geheimnisse aus diesem Tresor von { WORDS($device, -this-device-dative) } aus noch nicht verwenden. Öffne auf dem Computer mit dem Tresor in Alfonso die Seite „Computer“ und erlaube { WORDS($device, -this-device-dative) } den Zugriff auf den Tresor. Alternativ kannst du den Befehl unten auf dem Computer mit dem Tresor ausführen.
   *[other] Du kannst die Geheimnisse aus dem Tresor auf { $home } von { WORDS($device, -this-device-dative) } aus noch nicht verwenden. Öffne auf { $home } in Alfonso die Seite „Computer“ und erlaube { WORDS($device, -this-device-dative) } den Zugriff auf den Tresor. Alternativ kannst du den Befehl unten auf { $home } ausführen.
}
