catalog_not_confirmed = « { -model-catalog } » vérifie et charge sa liste de modèles. En attendant, aucun modèle n’est disponible.
    .help = { $computer ->
        [here] Réessayez dans une minute. Si cela dure plus de 15 minutes, redémarrez « { -model-catalog } » sur cet ordinateur.
        [unnamed] Réessayez dans une minute. Si cela dure plus de 15 minutes, redémarrez « { -model-catalog } » sur l’ordinateur.
       *[other] Réessayez dans une minute. Si cela dure plus de 15 minutes, redémarrez « { -model-catalog } » sur { $computer }.
    }
catalog_reloading = « { -ai-model-routing } » charge une nouvelle liste de modèles.
    .help = Réessayez dans un instant.
catalog_unreachable = « { -model-catalog } » ne répond pas, donc « { -ai-model-routing } » ne peut pas vérifier la liste des modèles.
    .help = { $computer ->
        [here] Réessayez dans un instant. Si cela continue, redémarrez « { -model-catalog } » sur cet ordinateur.
        [unnamed] Réessayez dans un instant. Si cela continue, redémarrez « { -model-catalog } » sur l’ordinateur.
       *[other] Réessayez dans un instant. Si cela continue, redémarrez « { -model-catalog } » sur { $computer }.
    }
catalog_unreadable = Il est impossible de vérifier en ce moment si la liste des modèles est encore valable, donc elle n’est pas utilisée.
    .help = { $computer ->
        [here] Réessayez dans quelques minutes. Si cela continue, redémarrez « { -model-catalog } » sur cet ordinateur.
        [unnamed] Réessayez dans quelques minutes. Si cela continue, redémarrez « { -model-catalog } » sur l’ordinateur.
       *[other] Réessayez dans quelques minutes. Si cela continue, redémarrez « { -model-catalog } » sur { $computer }.
    }
catalog_withdrawn = La liste des modèles a été retirée par sécurité, donc aucun modèle n’est disponible. Dès qu’une liste corrigée existera, elle sera chargée automatiquement.
    .help = Regardez s’il existe une version plus récente de « { -model-catalog } ».
keys_withheld = { $category ->
        [llm-gateway] « { -ai-model-routing } » n’a pas l’autorisation de voir quelles clés sont enregistrées pour des services comme OpenRouter, qui transmettent les demandes à de nombreux fournisseurs d’IA.
        [media-provider] « { -ai-model-routing } » n’a pas l’autorisation de voir quelles clés sont enregistrées pour les images, la vidéo et la voix.
       *[other] « { -ai-model-routing } » n’a pas l’autorisation de voir quelles clés sont enregistrées pour des fournisseurs d’IA comme Anthropic.
    }
    .help = { $computer ->
        [here] Autorisez-le sur cet ordinateur, dans les réglages de « { -ai-model-routing } ».
        [unnamed] Autorisez-le sur l’ordinateur, dans les réglages de « { -ai-model-routing } ».
       *[other] Autorisez-le sur { $computer }, dans les réglages de « { -ai-model-routing } ».
    }
loading_data = « { -ai-model-routing } » est encore en train de démarrer et charge ses données.
    .help = Réessayez dans un instant.
loading_settings = « { -ai-model-routing } » est encore en train de démarrer et charge ses réglages.
    .help = Réessayez dans un instant.
logins_loading = « { -ai-model-routing } » est encore en train de charger les sessions et les clés.
    .help = Réessayez dans un instant.
logins_missing = « { -ai-model-routing } » n’a trouvé aucune session ni aucune clé utilisable.
    .help = Connectez-vous chez un fournisseur d’IA ou enregistrez une clé.
logins_stale = « { -ai-model-routing } » ne peut pas utiliser sa liste de sessions et de clés, car elle n’est plus à jour.
    .help = { $computer ->
        [here] Réessayez dans un instant. Si cela continue, vérifiez que le { -credential-vault } est en marche sur cet ordinateur.
        [unnamed] Réessayez dans un instant. Si cela continue, vérifiez que le { -credential-vault } est en marche sur l’ordinateur.
       *[other] Réessayez dans un instant. Si cela continue, vérifiez que le { -credential-vault } est en marche sur { $computer }.
    }
prices_pending = Les prix des modèles ne sont pas encore chargés, donc rien de nouveau ne peut commencer.
    .help = Réessayez dans un instant.
settings_invalid = { $previous ->
        [kept] La dernière modification des réglages de « { -ai-model-routing } » contient une erreur, donc elle n’est pas prise en compte. Tout fonctionne comme avant, avec les réglages précédents.
       *[other] « { -ai-model-routing } » ne peut pas démarrer, car ses réglages contiennent une erreur.
    }
    .help = Regardez ce qui ne va pas, puis corrigez-le.
settings_not_delivered = { $previous ->
        [kept] La dernière modification des réglages de « { -ai-model-routing } » n’est pas encore arrivée, donc elle n’est pas encore prise en compte. Tout fonctionne comme avant, avec les réglages précédents.
       *[other] « { -ai-model-routing } » n’a pas encore reçu ses réglages, donc il ne peut pas démarrer.
    }
    .help = { $previous ->
        [kept] Si cela continue, regardez pourquoi les réglages ne sont pas arrivés.
       *[other] Réessayez dans un instant. Si cela continue, regardez pourquoi les réglages ne sont pas arrivés.
    }
spending_approval_pending = Cette demande attend l’autorisation de dépenser plus.
    .help = Regardez l’approbation en attente.
spending_check_refused = Le contrôle des dépenses n’a pas autorisé cette demande.
    .help = Vérifiez les réglages de dépenses.
spending_limit = { $until ->
        [missing] Une limite de dépenses empêche cette demande.
       *[other] Une limite de dépenses empêche cette demande. Début de la prochaine période : { $until }.
    }
    .help = Vérifiez la limite ou attendez la prochaine période de dépenses.
spending_totals_unavailable = Les dépenses sur d’autres ordinateurs n’ont pas pu être vérifiées.
    .help = Vérifiez la connexion de ces ordinateurs.
