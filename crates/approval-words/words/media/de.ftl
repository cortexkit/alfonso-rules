media_a_day = { $amount } pro Tag
media_a_month = { $amount } pro Monat
media_a_project = Ein Projekt
media_a_provider = ein Anbieter, den { WORDS($device, -this-device) } nicht kennt
media_a_sign_in = Eine Anmeldung
media_a_workspace = Ein Arbeitsbereich
media_all = Alle erzeugten Medien
media_ask_every_time = Jedes Mal fragen
media_asked_by = Warum du gefragt wirst
media_cost = Kosten
media_cost_short = Kosten: { $amount }
media_default_ask = Kein Medienbudget festgelegt · Jedes Mal fragen (Standard)
media_estimate_short = Geschätzt: { $amount } · Zu reservieren: { $reserved }
media_estimated_cost = Geschätzte Kosten
media_everyone = Alle Fonsos
media_exceeds = { $allowances ->
    [0] { $limits ->
        [1] Diese Anfrage überschreitet ein Ausgabenlimit.
       *[other] Diese Anfrage überschreitet { $limits } Ausgabenlimits.
    }
    [1] { $limits ->
        [0] Diese Anfrage überschreitet ein Medienbudget.
        [1] Diese Anfrage überschreitet ein Medienbudget und ein Ausgabenlimit.
       *[other] Diese Anfrage überschreitet ein Medienbudget und { $limits } Ausgabenlimits.
    }
   *[other] { $limits ->
        [0] Diese Anfrage überschreitet { $allowances } Medienbudgets.
        [1] Diese Anfrage überschreitet { $allowances } Medienbudgets und ein Ausgabenlimit.
       *[other] Diese Anfrage überschreitet { $allowances } Medienbudgets und { $limits } Ausgabenlimits.
    }
}
media_images = Bilder
media_left = { $amount } übrig
media_may_cost_more = Der Anbieter kann mehr als den reservierten Betrag berechnen.
media_model = Modell
media_fonso_label = { $fonso ->
    [unnamed] Ein Fonso
   *[other] { $fonso }
}
media_music = Musik
media_one_off = Einmalig { $amount }
media_only_this_one = „Einmal genehmigen“ gilt nur für diese Anfrage.
media_other = Andere Medien
media_speech = Sprachausgabe
media_spending_limit = Ausgabenlimit
media_to_reserve = { $amount } · { $reserved } zu reservieren
media_transcription = Transkription
media_unshown = Kann auf { WORDS($device, -this-device-dative) } nicht angezeigt werden
media_video = Video
media_wants = { $fonso ->
    [unnamed] Ein Fonso möchte „{ $output }“ erstellen
   *[other] { $fonso } möchte „{ $output }“ erstellen
}
media_wants_unnamed = { $fonso ->
    [unnamed] Ein Fonso möchte Medien erstellen
   *[other] { $fonso } möchte Medien erstellen
}
spending_for = Für { $fonso }
