catalog_not_confirmed = La première liste de modèles n’est pas encore arrivée, donc aucun modèle n’est disponible.
    .help = { $computer ->
        [here] Vérifiez la connexion à internet sur cet ordinateur. La liste sera ensuite chargée automatiquement.
        [unnamed] Vérifiez la connexion à internet sur l’ordinateur. La liste sera ensuite chargée automatiquement.
       *[other] Vérifiez la connexion à internet sur { $computer }. La liste sera ensuite chargée automatiquement.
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
        [here] Réessayez dans une minute. Si cela continue, regardez l’état de « { -model-catalog } » sur cet ordinateur.
        [unnamed] Réessayez dans une minute. Si cela continue, regardez l’état de « { -model-catalog } » sur l’ordinateur.
       *[other] Réessayez dans une minute. Si cela continue, regardez l’état de « { -model-catalog } » sur { $computer }.
    }
catalog_withdrawn = La liste des modèles a été retirée par sécurité, donc aucun modèle n’est disponible. Dès qu’une liste corrigée existera, elle sera chargée automatiquement.
concurrent_limit = Trop de demandes sont en cours en même temps, donc celle-ci n’a pas pu commencer.
    .help = { $delay ->
        [missing] Réessayez quand l’une d’elles sera terminée.
       *[other] Réessayez dans { $delay }.
    }
effort_unavailable = { $provider ->
        [missing] Le modèle choisi ne propose pas le niveau de réflexion réglé pour lui.
       *[other] Le modèle { $provider } choisi ne propose pas le niveau de réflexion réglé pour lui.
    }
    .help = Choisissez un autre niveau ou un autre modèle.
engine_unavailable = { $kind ->
        [missing] Aucun de vos modèles pour les images, la vidéo et la voix ne peut s’en charger en ce moment.
        [transcribe] Aucun de vos modèles ne peut convertir un enregistrement en texte en ce moment.
        [stream_transcribe] Aucun de vos modèles ne peut convertir la voix en texte en direct en ce moment.
        [synthesize] Aucun de vos modèles ne peut lire un texte à voix haute en ce moment.
        [image] Aucun de vos modèles ne peut créer d’images en ce moment.
        [video] Aucun de vos modèles ne peut créer de vidéos en ce moment.
        [realtime] Aucun de vos modèles ne peut prendre un appel vocal en ce moment.
       *[other] Aucun de vos modèles pour les images, la vidéo et la voix ne peut s’en charger en ce moment.
    }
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
        [here] Réessayez dans un instant. Si cela continue, vérifiez que le { -credential-vault } est en marche et déverrouillé sur cet ordinateur.
        [unnamed] Réessayez dans un instant. Si cela continue, vérifiez que le { -credential-vault } est en marche et déverrouillé sur l’ordinateur.
       *[other] Réessayez dans un instant. Si cela continue, vérifiez que le { -credential-vault } est en marche et déverrouillé sur { $computer }.
    }
model_choice_invalid = { $field ->
        [missing] Le modèle choisi pour cela ne peut pas être utilisé.
        [pin] Aucun modèle ne porte le nom choisi pour cela.
        [pin_slot] Le choix de modèle enregistré pour cela est introuvable.
       *[other] Le modèle choisi pour cela ne peut pas être utilisé.
    }
    .help = { $field ->
        [missing] Choisissez un autre modèle.
        [pin] Choisissez un autre modèle.
        [pin_slot] Choisissez à nouveau un modèle dans les réglages de « { -ai-model-routing } ».
       *[other] Choisissez un autre modèle.
    }
model_missing = { $provider ->
        [missing] Le modèle choisi n’est pas dans la liste des modèles.
       *[other] Le modèle { $provider } choisi n’est pas dans la liste des modèles.
    }
    .help = Choisissez un autre modèle.
model_paused = { $provider ->
        [missing] Le modèle prévu pour cela a rencontré des erreurs, donc il est en pause pour un moment.
       *[other] Le modèle { $provider } prévu pour cela a rencontré des erreurs, donc il est en pause pour un moment.
    }
    .help = { $delay ->
        [missing] Réessayez plus tard ou choisissez un autre modèle.
       *[other] Réessayez dans { $delay } ou choisissez un autre modèle.
    }
model_retired = { $company ->
        [missing] Le modèle choisi n’est plus proposé.
       *[other] { $company } ne propose plus le modèle choisi.
    }
    .help = Choisissez un autre modèle.
no_suitable_model = Aucun des modèles qui pourraient faire cela n’est utilisable en ce moment.
    .help = Autorisez davantage de modèles dans les réglages de « { -ai-model-routing } » ou connectez-vous à un autre compte.
paid_use_not_allowed = { $provider ->
        [missing] Un modèle capable de faire cela a besoin d’une clé dont chaque utilisation coûte de l’argent. Vous n’avez pas autorisé l’utilisation automatique de cette clé, donc rien n’a été dépensé.
       *[other] Un modèle capable de faire cela a besoin de votre clé { $provider }, dont chaque utilisation coûte de l’argent. Vous n’avez pas autorisé l’utilisation automatique de cette clé, donc rien n’a été dépensé.
    }
    .help = Si vous le souhaitez, autorisez-la dans les réglages de « { -ai-model-routing } ».
prices_pending = Les prix des modèles ne sont pas encore chargés, donc rien de nouveau ne peut commencer.
    .help = Réessayez dans un instant.
prompt_too_large = C’est trop long pour tous les modèles utilisables en ce moment.
    .help = Raccourcissez le texte ou choisissez un modèle qui peut en lire plus.
provider_verification_required = { $company ->
        [missing] Le fournisseur de ce modèle demande que vous validiez d’abord votre compte.
       *[other] { $company } demande que vous validiez d’abord votre compte.
    }
    .help = { $company ->
        [missing] Ouvrez ce compte dans vos sessions et vos clés, et suivez les instructions du fournisseur. Réessayez ensuite.
       *[other] Ouvrez votre compte { $company } dans vos sessions et vos clés, et suivez les instructions du fournisseur. Réessayez ensuite.
    }
quality_unavailable = Aucun des modèles utilisables en ce moment n’est assez bon pour cela.
    .help = Autorisez davantage de modèles dans les réglages de « { -ai-model-routing } » ou connectez-vous à un autre compte.
quota_exhausted = { $provider ->
        [missing] La limite de votre abonnement est atteinte.
       *[other] La limite de votre abonnement { $provider } est atteinte pour l’instant.
    }
    .help = { $when ->
        [missing] Attendez la réinitialisation ou choisissez un modèle d’un autre abonnement.
       *[other] Il sera à nouveau utilisable à ce moment : { $when }. D’ici là, vous pouvez choisir un modèle d’un autre abonnement.
    }
quota_reserved = { $provider ->
        [missing] Ce qui reste de votre abonnement est gardé pour d’autres travaux, donc cela n’a pas été utilisé ici. C’est un réglage que vous avez choisi.
       *[other] Ce qui reste de votre abonnement { $provider } est gardé pour d’autres travaux, donc cela n’a pas été utilisé ici. C’est un réglage que vous avez choisi.
    }
    .help = Attendez la réinitialisation, choisissez un autre modèle ou gardez-en moins dans les réglages de « { -ai-model-routing } ».
required_feature_missing = Aucun des modèles utilisables en ce moment n’a tout ce qu’il faut pour cela.
    .help = Autorisez davantage de modèles dans les réglages de « { -ai-model-routing } » ou connectez-vous à un autre compte.
reset_in_progress = { $provider ->
        [missing] La limite de votre abonnement est atteinte, donc une réinitialisation en réserve est en cours d’utilisation.
       *[other] La limite de votre abonnement { $provider } est atteinte, donc une réinitialisation en réserve est en cours d’utilisation.
    }
    .help = Elle fait repartir les limites à zéro. Réessayez dans un instant.
runner_unavailable = { $computer ->
        [here] Aucun des programmes autorisés sur cet ordinateur ne peut s’en charger.
        [unnamed] Aucun des programmes autorisés sur l’ordinateur ne peut s’en charger.
       *[other] Aucun des programmes autorisés sur { $computer } ne peut s’en charger.
    }
    .help = Vérifiez que « { -model-runner } » est en marche et regardez dans les réglages de « { -ai-model-routing } » quels programmes sont autorisés.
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
task_missing = « { -ai-model-routing } » ne sait pas à quoi cela sert, donc aucun modèle n’a été choisi. L’erreur vient de nous, pas de vous.
    .help = Réessayez dans un instant. Si cela continue, envoyez un rapport de diagnostic pour que la cause puisse être trouvée.
task_not_allowed = Une partie de { -cortexkit } a demandé un modèle pour quelque chose qui ne la concerne pas, donc elle n’en a pas reçu. L’erreur vient de nous, pas de vous.
    .help = Envoyez un rapport de diagnostic pour que la cause puisse être trouvée.
