history_a_permission = Une autorisation

history_a_request = Une demande

history_alfonso_on = Alfonso sur { $computer }

history_all_fonsos = Tous les Fonsos

history_allowed = Autorisé

history_allowed_again = De nouveau autorisé

history_and_others = { $count ->
    [one] { $name } et { NUMBER($count) } autre
   *[other] { $name } et { NUMBER($count) } autres
}

history_answer = Réponse

history_answer_unknown = On ne sait pas quelle réponse a été donnée

history_answered_by = Réponse donnée par

history_asked_on = { $computer ->
    [unnamed] Demande présentée par { $name }, sur l’ordinateur
   *[other] Demande présentée par { $name }, sur { $computer }
}

history_by = par { $fonso }

history_by_unknown = on ne sait pas par qui

history_by_unknown_first = On ne sait pas

history_checking = { $computer ->
    [unnamed] La réponse envoyée par l’ordinateur a été perdue. On vérifie si l’historique a été supprimé…
   *[other] La réponse envoyée par { $computer } a été perdue. On vérifie si l’historique a été supprimé…
}

history_day = { DAY($time) }

history_delete_ask = { $computer ->
    [unnamed] Supprimer l’historique sur l’ordinateur ?
   *[other] Supprimer l’historique sur { $computer } ?
}

history_delete_backups = Ces entrées restent dans les sauvegardes jusqu’à ce que des sauvegardes plus récentes les remplacent. Une ligne reste dans la liste pour indiquer que vous avez supprimé l’historique, quand et sur quel appareil.

history_delete_on = { $computer ->
    [unnamed] Supprimer l’historique sur l’ordinateur…
   *[other] Supprimer l’historique sur { $computer }…
}

history_delete_permissions = Vos autorisations restent telles quelles.

history_delete_reason = { $computer ->
    [unnamed] Supprimer l’historique de vos réponses sur l’ordinateur
   *[other] Supprimer l’historique de vos réponses sur { $computer }
}

history_delete_what = { $computer ->
    [unnamed] Supprime la liste de vos réponses conservée sur l’ordinateur.
   *[other] Supprime la liste de vos réponses conservée sur { $computer }.
}

history_delete_yes = { $check_by ->
    [icon] Supprimer
    [then_verify] Supprimer, puis vérifier que c’est vous
   *[other] Supprimer avec { WORDS($check_by, -check-method) }
}

history_deleted = Supprimé

history_deleting = { $computer ->
    [unnamed] Suppression de l’historique sur l’ordinateur…
   *[other] Suppression de l’historique sur { $computer }…
}

history_device_unknown = un appareil que cette application ne connaît pas

history_device_unknown_first = Un appareil que cette application ne connaît pas

history_done = { $computer ->
    [unnamed] L’historique sur l’ordinateur a été supprimé.
   *[other] L’historique sur { $computer } a été supprimé.
}

history_everybody = Tout le monde

history_for = Pour { $fonsos }

history_for_on = { $computer ->
    [unnamed] Pour { $name }, sur l’ordinateur
   *[other] Pour { $name }, sur { $computer }
}

history_for_worker_on = { $computer ->
    [unnamed] Pour un agent auxiliaire lancé par { $fonso }, sur l’ordinateur
   *[other] Pour un agent auxiliaire lancé par { $fonso }, sur { $computer }
}

history_from = Depuis

history_incomplete = Cette version d’Alfonso ne peut pas tout afficher.

history_its_answer = Réponse donnée par { $fonso }

history_missing_before = Il manque ici ses réponses d’avant cette date : { $date }.

history_needs_update = { $computer } a besoin d’une mise à jour pour conserver un historique.

history_no_check = { WORDS($device, -this-device-first) } ne peut pas confirmer que c’est vous pour le moment. Rien n’a été supprimé.

history_nobody = On ne sait pas qui a fait la demande

history_none = Aucun résultat avec ce filtre.

history_not_allowed = Non autorisé

history_not_known = { $computer ->
    [unnamed] On ne sait pas si l’ordinateur a supprimé l’historique. Vérifiez quand l’ordinateur sera de nouveau joignable.
   *[other] On ne sait pas si { $computer } a supprimé l’historique. Vérifiez quand l’ordinateur sera de nouveau joignable.
}

history_not_reached = { $computer ->
    [unnamed] Rien n’a été supprimé. Impossible de joindre l’ordinateur.
   *[other] Rien n’a été supprimé. Impossible de joindre { $computer }.
}

history_not_read = { $computer ->
    [unnamed] L’historique sur l’ordinateur n’a pas pu être lu à l’instant.
   *[other] L’historique sur { $computer } n’a pas pu être lu à l’instant.
}

history_not_shown = { $computer ->
    [unnamed] Les réponses conservées sur l’ordinateur ne peuvent pas s’afficher pour le moment.
   *[other] Les réponses conservées sur { $computer } ne peuvent pas s’afficher pour le moment.
}

history_not_verified = { $computer ->
    [unnamed] L’historique sur l’ordinateur n’a pas été supprimé. La confirmation de votre identité n’a pas abouti.
   *[other] L’historique sur { $computer } n’a pas été supprimé. La confirmation de votre identité n’a pas abouti.
}

history_not_whole = La liste est incomplète.

history_nothing = Rien pour l’instant. Quand vous répondez à une demande, elle apparaît ici.

history_older = Lecture des réponses plus anciennes…

history_on_the_page = Sur la page « Autorisations »

history_page = Demande traitée

history_permissions = Autorisations pour { $fonso }

history_part = { $module ->
    [prefrontal] { -agent-coordination }
    [broca] { -model-runner }
    [thalamus] { -third-party-harnesses }
    [insula] { -usage-limits }
    [claustrum] { -credential-vault }
    [callosum] { -connected-devices }
    [entorhinal] { -fonsos-and-projects }
    [astrocyte] { -spending-tracker }
    [basal] { -automations }
    [occipital] { -chat-views }
    [colliculus] { -voice-and-media }
    [engram] { -backup-and-restore }
    [motor] { -remote-builds }
    [plexus] { -service-connections }
    [cingulate] { -approvals }
    [fusiform] { -model-catalog }
    [striatum] { -ai-model-routing }
    [magic_context] { -context-and-memory-manager }
    [cerebellum] { -browser-and-computer-use }
    [synapse] { -local-ai-engine }
    [aft] { -agent-foundational-toolkit }
   *[other] { -cortexkit }
}
history_pull = Tirez vers le bas pour réessayer.

history_reading = Chargement de l’historique…

history_refused = { $computer } a refusé la demande, l’historique n’y a donc pas été supprimé.

history_removed = Retiré

history_revoked = Révoquée

history_shortened = Raccourci lors de l’enregistrement.

history_show_all = Tout afficher

history_still_reading = { $computer ->
    [unnamed] Chargement encore en cours des réponses conservées sur l’ordinateur…
   *[other] Chargement encore en cours des réponses conservées sur { $computer }…
}

history_still_there = { $computer ->
    [unnamed] L’historique sur l’ordinateur est toujours là.
   *[other] L’historique sur { $computer } est toujours là.
}

history_this_device = { WORDS($device, -this-device) }

history_this_device_first = { WORDS($device, -this-device-first) }

history_time = { $time }

history_title = Historique

history_unpaired = un appareil qui n’est plus associé

history_unpaired_alfonso_on = Alfonso sur { $computer } (ordinateur qui n’est plus associé)

history_unpaired_first = Un appareil qui n’est plus associé

history_unpaired_named = Appareil { $device_name } (n’est plus associé)

history_unreadable = { $count ->
    [one] { $computer ->
        [unnamed] { NUMBER($count) } réponse sur l’ordinateur ne peut pas être affichée par cette version.
       *[other] { NUMBER($count) } réponse sur { $computer } ne peut pas être affichée par cette version.
    }
    [many] { $computer ->
        [unnamed] { NUMBER($count) } de réponses sur l’ordinateur ne peuvent pas être affichées par cette version.
       *[other] { NUMBER($count) } de réponses sur { $computer } ne peuvent pas être affichées par cette version.
    }
   *[other] { $computer ->
        [unnamed] { NUMBER($count) } réponses sur l’ordinateur ne peuvent pas être affichées par cette version.
       *[other] { NUMBER($count) } réponses sur { $computer } ne peuvent pas être affichées par cette version.
    }
}

history_verified = Confirmée

history_verify = Confirmation de votre identité

history_was_deleted = Historique supprimé

history_when = Date et heure

history_worker = { $fonso ->
    [unnamed] Agent auxiliaire lancé par un Fonso inconnu
   *[other] Agent auxiliaire lancé par { $fonso }
}

history_worker_asked_on = { $computer ->
    [unnamed] Demande présentée par un agent auxiliaire lancé par { $fonso }, sur l’ordinateur
   *[other] Demande présentée par un agent auxiliaire lancé par { $fonso }, sur { $computer }
}

history_you = Vous

history_your_answer = Votre réponse

history_your_fonsos = Vos Fonsos
