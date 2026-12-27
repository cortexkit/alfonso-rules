approvals_unavailable = « { -approvals } » n’est pas disponible, donc aucun travail payant qui demande une approbation ne peut commencer.
breakdown_unavailable = Cette catégorie n’est pas disponible pour ce rapport.
    .help = Choisissez une autre catégorie.
breakdowns_incompatible = Ces catégories ne peuvent pas être utilisées ensemble dans un rapport.
    .help = Choisissez une autre combinaison.
call_not_found = « { -spending-tracker } » n’a pas trouvé cet appel au modèle.
combined_read_unavailable = « { -spending-tracker } » n’a pas pu réunir les chiffres de tous vos ordinateurs.
    .help = Choisissez un seul ordinateur ou réessayez plus tard.
filter_empty = Aucune valeur n’est sélectionnée dans l’un des filtres.
    .help = Sélectionnez une valeur ou retirez le filtre.
freshness_unknown = « { -spending-tracker } » n’a pas pu vérifier si ses données sont à jour.
    .help = Si cela continue, laissez CortexKit se vérifier lui-même.
history_not_supported = Cette version de « { -spending-tracker } » ne peut pas afficher l’historique du cache de ce programme.
hour_offset_unsupported = Les chiffres par heure n’existent que si le décalage avec UTC est un nombre entier d’heures pendant toute la période.
    .help = Choisissez les chiffres par jour ou utilisez UTC.
invalid_date_range = Le rapport doit commencer avant sa date de fin.
limits_not_updated = « { -spending-tracker } » n’a pas pu mettre à jour les totaux des limites de dépenses. Des chiffres plus anciens sont peut-être encore utilisés.
limits_use_utc = { $computer ->
        [here] Le fuseau horaire de cet ordinateur n’est pas connu. Les limites de dépenses par jour et par mois y repartent à zéro à minuit UTC.
        [unnamed] Le fuseau horaire d’un ordinateur n’est pas connu. Les limites de dépenses par jour et par mois y repartent à zéro à minuit UTC.
       *[other] Le fuseau horaire de { $computer } n’est pas connu. Les limites de dépenses par jour et par mois y repartent à zéro à minuit UTC.
    }
    .help = { $computer ->
        [here] Vérifiez le fuseau horaire de cet ordinateur.
        [unnamed] Vérifiez le fuseau horaire de l’ordinateur.
       *[other] Vérifiez le fuseau horaire de { $computer }.
    }
period_too_long = La période choisie est trop longue pour ce rapport.
    .help = Choisissez une période plus courte.
recording_failed = { $program ->
        [missing] { $module ->
            [missing] « { -spending-tracker } » a eu du mal à enregistrer de nouveaux appels à des modèles.
           *[other] « { -spending-tracker } » a eu du mal à enregistrer de nouveaux appels de « { $module } » à des modèles.
        }
       *[other] { $module ->
            [missing] « { -spending-tracker } » a eu du mal à enregistrer de nouveaux appels de { $program } à des modèles.
           *[other] « { -spending-tracker } » a eu du mal à enregistrer de nouveaux appels de { $program } dans « { $module } » à des modèles.
        }
    }
    .help = Regardez l’état de « { -spending-tracker } » pour voir les détails.
records_late = { $program ->
        [missing] { $module ->
            [missing] « { -spending-tracker } » n’a pas reçu de données récentes.
           *[other] « { -spending-tracker } » n’a pas reçu de données récentes de « { $module } ».
        }
       *[other] { $module ->
            [missing] « { -spending-tracker } » n’a pas reçu de données récentes de { $program }.
           *[other] « { -spending-tracker } » n’a pas reçu de données récentes de { $program } dans « { $module } ».
        }
    }
records_skipped = { $program ->
        [missing] { $module ->
            [missing] « { -spending-tracker } » n’a pas pu lire certains nouveaux enregistrements. Il manque peut-être des dépenses.
           *[other] « { -spending-tracker } » n’a pas pu lire certains nouveaux enregistrements de « { $module } ». Il manque peut-être des dépenses.
        }
       *[other] { $module ->
            [missing] « { -spending-tracker } » n’a pas pu lire certains nouveaux enregistrements de { $program }. Il manque peut-être des dépenses.
           *[other] « { -spending-tracker } » n’a pas pu lire certains nouveaux enregistrements de { $program } dans « { $module } ». Il manque peut-être des dépenses.
        }
    }
    .help = Regardez s’il existe une mise à jour de CortexKit.
reply_too_large = Le résultat est trop volumineux pour une seule réponse.
    .help = Demandez moins de données à la fois.
run_not_found = « { -spending-tracker } » n’a pas trouvé cette exécution.
settings_not_applied = « { -spending-tracker } » n’a pas pu appliquer les nouveaux réglages. Les précédents restent valables.
    .help = Vérifiez vos réglages de dépenses.
shared_totals_unavailable = { $computer ->
        [here] Cet ordinateur n’a pas pu échanger les totaux des dépenses avec vos autres ordinateurs. Il n’autorisera aucun nouveau travail payant soumis à une limite de dépenses.
        [unnamed] Un ordinateur n’a pas pu échanger les totaux des dépenses avec vos autres ordinateurs. Il n’autorisera aucun nouveau travail payant soumis à une limite de dépenses.
       *[other] { $computer } n’a pas pu échanger les totaux des dépenses avec vos autres ordinateurs. Aucun nouveau travail payant soumis à une limite de dépenses n’y sera autorisé.
    }
shared_totals_unreadable = { $computer ->
        [here] Cet ordinateur n’a pas pu lire les totaux des dépenses d’un autre ordinateur. Il n’autorisera aucun nouveau travail payant soumis à une limite de dépenses.
        [unnamed] Un ordinateur n’a pas pu lire les totaux des dépenses d’un autre. Il n’autorisera aucun nouveau travail payant soumis à une limite de dépenses.
       *[other] { $computer } n’a pas pu lire les totaux des dépenses d’un autre ordinateur. Aucun nouveau travail payant soumis à une limite de dépenses n’y sera autorisé.
    }
    .help = Regardez sur tous vos ordinateurs s’il existe une mise à jour de CortexKit.
step_position_expired = La position enregistrée n’existe plus dans l’historique en direct.
    .help = Rechargez les étapes.
unknown_time_zone = « { -spending-tracker } » ne reconnaît pas ce fuseau horaire.
    .help = Choisissez un autre fuseau horaire.
