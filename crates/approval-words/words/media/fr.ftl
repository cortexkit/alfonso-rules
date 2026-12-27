media_a_day = { $amount } par jour
media_a_month = { $amount } par mois
media_a_project = Un projet
media_a_provider = un fournisseur que { WORDS($device, -this-device) } ne connaît pas
media_a_sign_in = Une session
media_a_workspace = Un espace de travail
media_all = Tous les médias générés
media_ask_every_time = Demander à chaque fois
media_asked_by = Raison de la demande
media_cost = Coût
media_cost_short = Coût : { $amount }
media_default_ask = Aucun budget médias défini · Demander à chaque fois (par défaut)
media_estimate_short = Estimation : { $amount } · À réserver : { $reserved }
media_estimated_cost = Coût estimé
media_everyone = Tous les Fonsos
media_exceeds = { $allowances ->
    [0] { $limits ->
        [1] Cette demande dépasserait une limite de dépenses.
        [many] Cette demande dépasserait { $limits } de limites de dépenses.
       *[other] Cette demande dépasserait { $limits } limites de dépenses.
    }
    [1] { $limits ->
        [0] Cette demande dépasserait un budget médias.
        [1] Cette demande dépasserait un budget médias et une limite de dépenses.
        [many] Cette demande dépasserait un budget médias et { $limits } de limites de dépenses.
       *[other] Cette demande dépasserait un budget médias et { $limits } limites de dépenses.
    }
    [many] { $limits ->
        [0] Cette demande dépasserait { $allowances } de budgets médias.
        [1] Cette demande dépasserait { $allowances } de budgets médias et une limite de dépenses.
        [many] Cette demande dépasserait { $allowances } de budgets médias et { $limits } de limites de dépenses.
       *[other] Cette demande dépasserait { $allowances } de budgets médias et { $limits } limites de dépenses.
    }
   *[other] { $limits ->
        [0] Cette demande dépasserait { $allowances } budgets médias.
        [1] Cette demande dépasserait { $allowances } budgets médias et une limite de dépenses.
        [many] Cette demande dépasserait { $allowances } budgets médias et { $limits } de limites de dépenses.
       *[other] Cette demande dépasserait { $allowances } budgets médias et { $limits } limites de dépenses.
    }
}
media_images = Images
media_left = Restant : { $amount }
media_may_cost_more = Le fournisseur peut facturer plus que le montant réservé.
media_model = Modèle
media_fonso_label = { $fonso ->
    [unnamed] Un Fonso
   *[other] { $fonso }
}
media_music = Musique
media_one_off = Budget médias sans renouvellement : { $amount }
media_only_this_one = « Approuver une fois » ne vaut que pour cette demande.
media_other = Autres médias
media_speech = Synthèse vocale
media_spending_limit = Limite de dépenses
media_to_reserve = { $amount } · { $reserved } à réserver
media_transcription = Transcription
media_unshown = Impossible à afficher sur { WORDS($device, -this-device) }
media_video = Vidéo
media_wants = { $fonso ->
    [unnamed] Un Fonso veut créer « { $output } »
   *[other] { $fonso } veut créer « { $output } »
}
media_wants_unnamed = { $fonso ->
    [unnamed] Un Fonso veut générer des médias
   *[other] { $fonso } veut générer des médias
}
spending_for = Pour { $fonso }
