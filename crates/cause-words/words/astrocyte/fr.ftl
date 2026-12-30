approvals_unavailable = « { -approvals } » n’est pas disponible, donc aucun travail payant qui demande une approbation ne peut commencer.
    .help = Réessayez dans un instant.
breakdown_unavailable = Cette catégorie n’est pas disponible pour ce rapport.
    .help = Choisissez une autre catégorie.
breakdowns_incompatible = Ces catégories ne peuvent pas être utilisées ensemble dans un rapport.
    .help = Choisissez une autre combinaison.
call_not_found = « { -spending-tracker } » n’a pas trouvé cette demande.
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
limits_not_updated = « { -spending-tracker } » n’a pas pu mettre à jour les totaux. Les dépenses pourraient dépasser une limite.
limits_use_utc = { $computer ->
        [here] Le fuseau horaire de cet ordinateur n’est pas connu. Les compteurs des limites de dépenses quotidiennes et mensuelles y sont remis à zéro à minuit UTC.
        [unnamed] Le fuseau horaire d’un ordinateur n’est pas connu. Les compteurs des limites de dépenses quotidiennes et mensuelles y sont remis à zéro à minuit UTC.
       *[other] Le fuseau horaire de { $computer } n’est pas connu. Les compteurs des limites de dépenses quotidiennes et mensuelles y sont remis à zéro à minuit UTC.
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
            [missing] « { -spending-tracker } » a eu du mal à enregistrer de nouvelles demandes.
           *[other] « { -spending-tracker } » a eu du mal à enregistrer de nouvelles demandes de « { $module } ».
        }
       *[other] { $module ->
            [missing] « { -spending-tracker } » a eu du mal à enregistrer de nouvelles demandes de { $program }.
           *[other] « { -spending-tracker } » a eu du mal à enregistrer de nouvelles demandes de { $program } dans « { $module } ».
        }
    }
    .help = Regardez l’état de « { -spending-tracker } » pour voir les détails.
records_late = { $program ->
        [missing] { $module ->
            [missing] « { -spending-tracker } » n’a pas reçu de données récentes. Les essais se poursuivent.
           *[other] « { -spending-tracker } » n’a pas reçu de données récentes de « { $module } ». Les essais se poursuivent.
        }
       *[other] { $module ->
            [missing] « { -spending-tracker } » n’a pas reçu de données récentes de { $program }. Les essais se poursuivent.
           *[other] « { -spending-tracker } » n’a pas reçu de données récentes de { $program } dans « { $module } ». Les essais se poursuivent.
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
run_not_found = Cette exécution est introuvable.
    .help = Son ordinateur ne figure peut-être plus dans la liste.
settings_not_applied = « { -spending-tracker } » n’a pas pu appliquer les nouveaux réglages. Les précédents restent valables.
    .help = Vérifiez vos réglages de dépenses.
shared_totals_unavailable = { $computer ->
        [here] Cet ordinateur n’a pas pu échanger les totaux des dépenses avec vos autres ordinateurs. Il n’autorisera aucun nouveau travail payant soumis à une limite de dépenses.
        [unnamed] Un ordinateur n’a pas pu échanger les totaux des dépenses avec vos autres ordinateurs. Il n’autorisera aucun nouveau travail payant soumis à une limite de dépenses.
       *[other] { $computer } n’a pas pu échanger les totaux des dépenses avec vos autres ordinateurs. Aucun nouveau travail payant soumis à une limite de dépenses n’y sera autorisé.
    }
    .help = Vérifiez la connexion à l’ordinateur principal. Le travail payant soumis à une limite pourra reprendre quand les totaux des dépenses seront à jour.
shared_totals_unreadable = { $computer ->
        [here] Cet ordinateur n’a pas pu lire les totaux des dépenses d’un autre ordinateur. Il n’autorisera aucun nouveau travail payant soumis à une limite de dépenses.
        [unnamed] Un ordinateur n’a pas pu lire les totaux des dépenses d’un autre. Il n’autorisera aucun nouveau travail payant soumis à une limite de dépenses.
       *[other] { $computer } n’a pas pu lire les totaux des dépenses d’un autre ordinateur. Aucun nouveau travail payant soumis à une limite de dépenses n’y sera autorisé.
    }
    .help = Regardez sur tous vos ordinateurs s’il existe une mise à jour de CortexKit.
spending_history_here = { $computer ->
        [here] Des dépenses sont déjà enregistrées sur cet ordinateur. Elles ont été gardées, et celles de la sauvegarde n’ont pas été ajoutées.
        [unnamed] Des dépenses sont déjà enregistrées sur l’ordinateur. Elles ont été gardées, et celles de la sauvegarde n’ont pas été ajoutées.
       *[other] Des dépenses sont déjà enregistrées sur { $computer }. Elles ont été gardées, et celles de la sauvegarde n’ont pas été ajoutées.
    }
    .help = Restaurez celles de la sauvegarde sur un ordinateur où aucune dépense n’est encore enregistrée.
step_position_expired = La position enregistrée n’est plus disponible dans l’historique en direct.
    .help = Rechargez les étapes.
store_damaged = { $computer ->
        [here] Les données de dépenses de cet ordinateur sont endommagées.
        [unnamed] Les données de dépenses de l’ordinateur sont endommagées.
       *[other] Les données de dépenses sur { $computer } sont endommagées.
    }
    .help = Arrêtez « { -spending-tracker } », déplacez le dossier « { $folder } » ailleurs, puis relancez la restauration. L’ancien dossier reste tel quel.
unknown_time_zone = « { -spending-tracker } » ne reconnaît pas ce fuseau horaire.
    .help = Choisissez un autre fuseau horaire.

### Phrases: the texts of the cards that ask whether money may be spent

add_with_reservation = Avec la réservation précédente, cela ajouterait { $amount } au total.
allow_from_total = Autoriser jusqu’à { $extra } au-dessus des { $total } actuels
allow_once = Autoriser une fois
allow_over_limit = Autoriser jusqu’à { $extra } au-dessus de la limite
allow_run = Autoriser jusqu’à { $extra } de plus
allow_search = « Autoriser une fois » lance cette recherche.
already_counted = { $period ->
        [day] Le total d’aujourd’hui est déjà de { $total }, réservations comprises.
       *[month] Le total de ce mois-ci est déjà de { $total }, réservations comprises.
    }
amount = { $amount }
approval_ceiling = { $period ->
        [day] Total maximal aujourd’hui avec cette approbation
       *[month] Total maximal ce mois-ci avec cette approbation
    }
ask_once = L’autoriser une fois ?
blocked_at = La dépense reste bloquée tant que la limite est atteinte.
blocked_media = Sans approbation, la demande de médias reste bloquée.
blocked_over = La dépense reste bloquée tant qu’elle dépasse la limite.
blocked_request = Sans approbation, la demande reste bloquée.
blocked_step = Sans approbation, l’étape reste bloquée.
cost = Coût
daily_limit = Limite quotidienne
deny = Ne pas autoriser
estimated_request = Coût estimé de la demande
estimated_step = Coût estimé de l’étape
exceeds_allowance = Cela dépasserait un budget médias.
exceeds_limit = Cela dépasserait une limite de dépenses.
extra_run = En plus, pour cette exécution seulement
extra_step = En plus, pour cette étape seulement
images = { $count ->
        [one] { $count } image
        [many] { $count } d’images
       *[other] { $count } images
    }
limit_amount = { $period ->
        [day] { $scope ->
            [overall] Votre limite quotidienne est de { $limit }.
            [sign_in] La limite quotidienne de cette session est de { $limit }.
            [project] La limite quotidienne de ce projet est de { $limit }.
           *[alfonso] La limite quotidienne de ce Fonso est de { $limit }.
        }
       *[month] { $scope ->
            [overall] Votre limite mensuelle est de { $limit }.
            [sign_in] La limite mensuelle de cette session est de { $limit }.
            [project] La limite mensuelle de ce projet est de { $limit }.
           *[alfonso] La limite mensuelle de ce Fonso est de { $limit }.
        }
    }
limit_balance = Limite { $limit } ; comptabilisé { $counted } ; restant { $left }
limit_remaining = { $period ->
        [day] { $scope ->
            [overall] Il reste { $left } sur votre limite quotidienne de { $limit }, réservations déduites.
            [sign_in] Il reste { $left } sur la limite quotidienne de { $limit } de cette session, réservations déduites.
            [project] Il reste { $left } sur la limite quotidienne de { $limit } de ce projet, réservations déduites.
           *[alfonso] Il reste { $left } sur la limite quotidienne de { $limit } de ce Fonso, réservations déduites.
        }
       *[month] { $scope ->
            [overall] Il reste { $left } sur votre limite mensuelle de { $limit }, réservations déduites.
            [sign_in] Il reste { $left } sur la limite mensuelle de { $limit } de cette session, réservations déduites.
            [project] Il reste { $left } sur la limite mensuelle de { $limit } de ce projet, réservations déduites.
           *[alfonso] Il reste { $left } sur la limite mensuelle de { $limit } de ce Fonso, réservations déduites.
        }
    }
limit_used = { $period ->
        [day] { $scope ->
            [overall] Votre limite quotidienne de { $limit } est épuisée.
            [sign_in] La limite quotidienne de { $limit } de cette session est épuisée.
            [project] La limite quotidienne de { $limit } de ce projet est épuisée.
           *[alfonso] La limite quotidienne de { $limit } de ce Fonso est épuisée.
        }
       *[month] { $scope ->
            [overall] Votre limite mensuelle de { $limit } est épuisée.
            [sign_in] La limite mensuelle de { $limit } de cette session est épuisée.
            [project] La limite mensuelle de { $limit } de ce projet est épuisée.
           *[alfonso] La limite mensuelle de { $limit } de ce Fonso est épuisée.
        }
    }
make_for = Créer « { $output } » pour { $amount } ?
make_images = { $count ->
        [one] Créer { $count } image ?
        [many] Créer { $count } d’images ?
       *[other] Créer { $count } images ?
    }
make_music = { $count ->
        [one] Créer { $count } morceau de musique ?
        [many] Créer { $count } de morceaux de musique ?
       *[other] Créer { $count } morceaux de musique ?
    }
make_output = Créer « { $output } » ?
make_speech = Convertir le texte en parole ?
make_transcript = Transcrire ce qui est dit dans l’enregistrement ?
make_videos = { $count ->
        [one] Créer { $count } vidéo ?
        [many] Créer { $count } de vidéos ?
       *[other] Créer { $count } vidéos ?
    }
media_allowance = { $kind ->
        [media] { $media_scope ->
            [overall] Budget médias global
            [project] Budget médias du projet
            [alfonso] Budget médias du Fonso
           *[workspace] Budget médias de l’espace de travail
        }
        [image] { $media_scope ->
            [overall] Budget images global
            [project] Budget images du projet
            [alfonso] Budget images du Fonso
           *[workspace] Budget images de l’espace de travail
        }
        [video] { $media_scope ->
            [overall] Budget vidéo global
            [project] Budget vidéo du projet
            [alfonso] Budget vidéo du Fonso
           *[workspace] Budget vidéo de l’espace de travail
        }
        [speech] { $media_scope ->
            [overall] Budget synthèse vocale global
            [project] Budget synthèse vocale du projet
            [alfonso] Budget synthèse vocale du Fonso
           *[workspace] Budget synthèse vocale de l’espace de travail
        }
        [transcription] { $media_scope ->
            [overall] Budget transcription global
            [project] Budget transcription du projet
            [alfonso] Budget transcription du Fonso
           *[workspace] Budget transcription de l’espace de travail
        }
       *[music] { $media_scope ->
            [overall] Budget musique global
            [project] Budget musique du projet
            [alfonso] Budget musique du Fonso
           *[workspace] Budget musique de l’espace de travail
        }
    }
media_balance = Limite { $limit } ; restant { $left }
media_cost = Coût estimé : { $estimate } ; montant à réserver : { $reserve }
media_length = { $duration }
media_limit = { $period ->
        [day] { $scope ->
            [overall] Limite quotidienne globale
            [sign_in] Limite quotidienne de la session
            [project] Limite quotidienne du projet
           *[alfonso] Limite quotidienne du Fonso
        }
       *[month] { $scope ->
            [overall] Limite mensuelle globale
            [sign_in] Limite mensuelle de la session
            [project] Limite mensuelle du projet
           *[alfonso] Limite mensuelle du Fonso
        }
    }
media_reservation = Coût estimé : { $estimate }. Montant à réserver pour cette demande : { $reserve }.
media_size = { $width } × { $height }
media_title = Autoriser une dépense pour des médias ?
model = Modèle
monthly_limit = Limite mensuelle
music_pieces = { $count ->
        [one] { $count } morceau de musique
        [many] { $count } de morceaux de musique
       *[other] { $count } morceaux de musique
    }
need_approval = Pourquoi une approbation est nécessaire
no_allowance = Aucun budget médias n’est défini.
not_known = Inconnu
other_limit = { $period ->
        [day] { $scope ->
            [overall] Limite quotidienne globale
            [sign_in] Limite quotidienne de la session
            [project] Limite quotidienne du projet
           *[alfonso] Limite quotidienne du Fonso
        }
       *[month] { $scope ->
            [overall] Limite mensuelle globale
            [sign_in] Limite mensuelle de la session
            [project] Limite mensuelle du projet
           *[alfonso] Limite mensuelle du Fonso
        }
    }
output = Résultat
paid_month = Payé ce mois-ci
paid_today = Payé aujourd’hui
pending_price = Estimé, prix en attente
price = Prix
price_unknown = Le prix de cette demande n’est pas connu.
provider = Fournisseur
request_cost = Cette demande pourrait coûter { $amount }.
request_title = Autoriser cette demande à dépasser une limite de dépenses ?
reserved = Réservé
restored_reservation = En comptant la réservation précédente pour ce travail, le total augmenterait de { $amount }.
resume_search = Si l’agent n’attend plus le résultat, la recherche sera lancée quand il la reprendra.
rule_asks = Une règle sur les médias exige une approbation.
run_above_limit = { $period ->
        [day] Autoriser cette exécution à dépasser la limite d’au plus { $extra } aujourd’hui ?
       *[month] Autoriser cette exécution à dépasser la limite d’au plus { $extra } ce mois-ci ?
    }
run_above_total = { $period ->
        [day] Autoriser une hausse du total actuel ({ $total }) d’au plus { $extra } aujourd’hui pour cette exécution ?
       *[month] Autoriser une hausse du total actuel ({ $total }) d’au plus { $extra } ce mois-ci pour cette exécution ?
    }
run_from_total = Autoriser cette exécution jusqu’à { $extra } au-dessus des { $total } actuels ?
run_over_limit = Autoriser cette exécution jusqu’à { $extra } au-dessus de la limite ?
run_title = Autoriser jusqu’à { $extra } de plus pour cette exécution ?
search_resume = Sinon, ce programme devra reprendre la même recherche.
search_waiting = « Autoriser une fois » lance cette recherche si le programme qui l’a demandée attend encore.
speech_clips = { $count ->
        [one] { $count } clip vocal
        [many] { $count } de clips vocaux
       *[other] { $count } clips vocaux
    }
spending_limit = Limite de dépenses
spoken_characters = { $count ->
        [one] { $count } caractère
        [many] { $count } de caractères
       *[other] { $count } caractères
    }
step_above_limit = { $period ->
        [day] Autoriser seulement cette étape, qui dépasserait la limite de { $extra } aujourd’hui ?
       *[month] Autoriser seulement cette étape, qui dépasserait la limite de { $extra } ce mois-ci ?
    }
step_above_total = { $period ->
        [day] Autoriser seulement cette étape, qui ajouterait { $extra } au total actuel ({ $total }) aujourd’hui ?
       *[month] Autoriser seulement cette étape, qui ajouterait { $extra } au total actuel ({ $total }) ce mois-ci ?
    }
step_cost = La prochaine étape pourrait coûter { $amount }.
step_from_total = Autoriser cette étape jusqu’à { $extra } au-dessus des { $total } actuels ?
step_over_limit = Autoriser cette étape jusqu’à { $extra } au-dessus de la limite ?
step_title = Autoriser { $extra } de plus pour cette étape ?
tracker = « { -spending-tracker } »
transcripts = { $count ->
        [one] { $count } transcription
        [many] { $count } de transcriptions
       *[other] { $count } transcriptions
    }
videos = { $count ->
        [one] { $count } vidéo
        [many] { $count } de vidéos
       *[other] { $count } vidéos
    }
