account_check_pending = « { -ai-model-routing } » n’a pas encore fini de vérifier vos comptes.
    .help = { $delay ->
        [missing] Réessayez dans un instant.
       *[other] Réessayez dans { $delay }.
    }
account_choice_changed = Le choix du compte pour cette discussion n’est plus valable.
    .help = Le programme à l’origine de la demande doit choisir un compte à nouveau.
account_lists_differ = Aucun compte n’est autorisé à la fois dans les réglages de « { -ai-model-routing } » et pour le programme qui s’en charge.
    .help = Autorisez le même compte aux deux endroits.
account_paused = Le compte prévu pour cela est en pause pour un court moment.
    .help = { $delay ->
        [missing] Réessayez plus tard.
       *[other] Réessayez dans { $delay }.
    }
account_unavailable = Aucun de vos comptes ne peut être utilisé pour cela avec le modèle choisi.
    .help = Choisissez un autre modèle ou ajoutez un compte qui y a accès.
admission_conflict = Un problème est survenu lors du choix d’un compte. L’erreur vient de nous, pas de vous.
    .help = Si cela se reproduit, envoyez un rapport de diagnostic pour que la cause puisse être trouvée.
caller_not_allowed = Aucun de vos comptes n’est autorisé pour cela.
    .help = Vous reconnecter n’y changera rien. Choisissez un autre modèle. Si cela se reproduit, envoyez un rapport de diagnostic pour que la cause puisse être trouvée.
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
    .help = Si cela continue, regardez s’il y a des mises à jour.
concurrent_limit = Trop de demandes sont en cours en même temps, donc celle-ci n’a pas pu commencer.
    .help = { $delay ->
        [missing] Réessayez quand l’une d’elles sera terminée.
       *[other] Réessayez dans { $delay }.
    }
credit_exhausted = { $company ->
        [missing] Le crédit ne suffit pas pour cela.
       *[other] Votre crédit chez { $company } ne suffit pas pour cela.
    }
    .help = { $company ->
        [missing] Rechargez-le ou choisissez un autre modèle.
       *[other] Rechargez-le là-bas ou choisissez un autre modèle.
    }
current_speed_unavailable = Cela ne peut pas continuer à la même vitesse, car aucun de vos comptes ne la propose plus.
    .help = Réessayez ou choisissez une autre vitesse.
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
history_access = « { -ai-model-routing } » ne peut pas démarrer, car son fichier d’historique n’a pas pu être lu.
    .help = Vérifiez que le fichier et son dossier peuvent être ouverts.
history_check_due = « { -ai-model-routing } » vérifiera son fichier d’historique au prochain démarrage.
history_copy_found = Un deuxième fichier d’historique de « { -ai-model-routing } » a été trouvé.
    .help = Cela ne veut pas dire qu’un nouvel historique est déjà utilisé.
history_repair_pending = « { -ai-model-routing } » repartira d’un historique vide au prochain démarrage.
    .help = Vous n’avez rien à réparer.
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
login_check_failed = Une erreur s’est produite dans « { -ai-model-routing } », les sessions et les clés ne peuvent donc pas être lues.
    .help = Redémarrez « { -ai-model-routing } ».
login_needed = Aucune session ni aucune clé n’est utilisable pour le modèle choisi.
    .help = Ajoutez-en une ou choisissez un modèle pour lequel vous avez déjà une session.
login_without_provider = Le fournisseur de l’une de vos sessions ou de vos clés n’est pas connu. Aucun modèle n’est donc proposé pour cette session ou cette clé.
logins_loading = « { -ai-model-routing } » est encore en train de charger les sessions et les clés.
    .help = Réessayez dans un instant.
logins_missing = « { -ai-model-routing } » n’a trouvé aucune session ni aucune clé utilisable.
    .help = Connectez-vous chez un fournisseur d’IA ou enregistrez une clé.
logins_refresh_delayed = « { -ai-model-routing } » attend des nouvelles de vos sessions et de vos clés, et utilise une liste plus ancienne en attendant.
    .help = Un nouvel essai se fera automatiquement.
logins_stale = « { -ai-model-routing } » ne peut pas utiliser sa liste de sessions et de clés, car elle n’est plus à jour.
    .help = { $computer ->
        [here] Réessayez dans un instant. Si cela continue, vérifiez que le service « { -credential-vault } » est en marche et déverrouillé sur cet ordinateur.
        [unnamed] Réessayez dans un instant. Si cela continue, vérifiez que le service « { -credential-vault } » est en marche et déverrouillé sur l’ordinateur.
       *[other] Réessayez dans un instant. Si cela continue, vérifiez que le service « { -credential-vault } » est en marche et déverrouillé sur { $computer }.
    }
logins_unreadable = « { -ai-model-routing } » n’a pas pu lire toutes les entrées du « { -credential-vault } ».
    .help = Ce qui a pu être lu reste utilisable.
model_choice_disabled = Vos réglages n’autorisent aucun des modèles que vous pourriez choisir.
    .help = Vérifiez dans les réglages de « { -ai-model-routing } » quels modèles sont autorisés.
model_choice_invalid = { $field ->
        [missing] Le modèle choisi pour cela ne peut pas être utilisé.
        [pin] Aucun modèle ne porte le nom choisi pour cela.
        [pin_slot] Le choix de modèle pour cela n’est pas disponible.
       *[other] Le modèle choisi pour cela ne peut pas être utilisé.
    }
    .help = { $field ->
        [missing] Choisissez un autre modèle.
        [pin] Choisissez un autre modèle.
        [pin_slot] Choisissez à nouveau un modèle dans les réglages de « { -ai-model-routing } ».
       *[other] Choisissez un autre modèle.
    }
model_list_pending = { $module ->
        [missing] La liste des modèles n’est pas encore prête.
       *[other] « { $module } » prépare encore la liste des modèles.
    }
    .help = Réessayez dans une ou deux minutes.
model_missing = { $provider ->
        [missing] Le modèle choisi n’est pas dans la liste des modèles.
       *[other] Le modèle { $provider } choisi n’est pas dans la liste des modèles.
    }
    .help = Choisissez un autre modèle.
model_not_in_plan = { $provider ->
        [missing] Votre compte ne peut pas utiliser le modèle choisi.
       *[other] Votre compte { $provider } ne peut pas utiliser le modèle choisi.
    }
    .help = Choisissez un autre modèle ou ajoutez un compte qui y a accès.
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
no_matching_login = { $provider ->
        [missing] Aucune de vos sessions ni de vos clés ne fonctionne avec le programme choisi.
       *[other] Aucune de vos sessions ni de vos clés pour { $provider } ne fonctionne avec le programme choisi.
    }
    .help = Ajoutez-en une autre ou choisissez un autre programme.
no_suitable_model = Aucun des modèles qui pourraient faire cela n’est utilisable en ce moment.
    .help = Autorisez davantage de modèles dans les réglages de « { -ai-model-routing } » ou connectez-vous à un autre compte.
paid_use_not_allowed = { $provider ->
        [missing] Un modèle capable de faire cela a besoin d’une clé dont chaque utilisation coûte de l’argent. Vous n’avez pas autorisé l’utilisation automatique de cette clé, donc rien n’a été dépensé.
       *[other] Un modèle capable de faire cela a besoin de votre clé { $provider }, dont chaque utilisation coûte de l’argent. Vous n’avez pas autorisé l’utilisation automatique de cette clé, donc rien n’a été dépensé.
    }
    .help = Si vous le souhaitez, autorisez-la dans les réglages de « { -ai-model-routing } ».
prices_pending = Les prix des modèles ne sont pas encore chargés, donc rien de nouveau ne peut commencer.
    .help = Réessayez dans un instant.
program_disabled = { $computer ->
        [here] Le programme prévu pour cela est désactivé sur cet ordinateur.
        [unnamed] Le programme prévu pour cela est désactivé sur l’ordinateur.
       *[other] Le programme prévu pour cela est désactivé sur { $computer }.
    }
    .help = { $module ->
        [missing] Activez-le ou choisissez un autre programme.
       *[other] Activez-le dans les réglages de « { $module } » ou choisissez un autre programme.
    }
program_missing = { $computer ->
        [here] Le programme prévu pour cela n’est pas installé sur cet ordinateur.
        [unnamed] Le programme prévu pour cela n’est pas installé sur l’ordinateur.
       *[other] Le programme prévu pour cela n’est pas installé sur { $computer }.
    }
    .help = Installez-le ou choisissez un autre programme.
project_provider_not_allowed = { $provider ->
        [missing] Les réglages de ce projet n’autorisent pas ce choix de modèle pour cette tâche.
       *[other] Ce projet n’autorise pas cette tâche à utiliser { $provider }.
    }
    .help = Regardez quels fournisseurs les réglages du projet autorisent.
project_provider_rule_unusable = « { -ai-model-routing } » ne peut pas utiliser la liste des fournisseurs autorisés de ce projet.
    .help = Regardez la liste dans les réglages du projet, puis corrigez-la.
prompt_too_large = Les modèles utilisables en ce moment n’ont pas assez de place pour cette demande.
    .help = Choisissez un modèle qui peut en lire plus. Si votre message est long, le raccourcir peut aussi aider.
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
        [missing] Un compte a atteint sa limite d’utilisation.
       *[other] Un compte { $provider } a atteint sa limite d’utilisation.
    }
    .help = { $when ->
        [missing] Attendez la réinitialisation ou choisissez un autre modèle.
       *[other] Prochaine réinitialisation connue : { $when }. D’ici là, vous pouvez choisir un autre modèle.
    }
quota_reserved = { $provider ->
        [missing] Ce qui reste de votre abonnement est gardé pour d’autres travaux, donc cela n’a pas été utilisé ici. C’est un réglage que vous avez choisi.
       *[other] Ce qui reste de votre abonnement { $provider } est gardé pour d’autres travaux, donc cela n’a pas été utilisé ici. C’est un réglage que vous avez choisi.
    }
    .help = Attendez la réinitialisation, choisissez un autre modèle ou gardez-en moins dans les réglages de « { -ai-model-routing } ».
quota_unknown = On ne sait pas ce qu’il reste de votre abonnement, donc il n’est pas utilisé en ce moment.
    .help = Réessayez dans quelques minutes. Si cela continue, regardez l’abonnement dans « { -usage-limits } ».
requested_speed_unavailable = Aucun de vos comptes ne peut utiliser le modèle choisi à la vitesse choisie.
    .help = Choisissez une autre vitesse.
required_feature_missing = Aucun des modèles utilisables en ce moment n’a tout ce qu’il faut pour cela.
    .help = Autorisez davantage de modèles dans les réglages de « { -ai-model-routing } » ou connectez-vous à un autre compte.
reset_in_progress = { $provider ->
        [missing] La limite pour ce modèle est atteinte, donc une réinitialisation en réserve est en cours d’utilisation.
       *[other] La limite pour ce modèle avec votre abonnement { $provider } est atteinte, donc une réinitialisation en réserve est en cours d’utilisation.
    }
    .help = Elle fait repartir les limites à zéro. Réessayez dans un instant.
runner_unavailable = { $computer ->
        [here] Aucun des programmes autorisés sur cet ordinateur ne peut s’en charger.
        [unnamed] Aucun des programmes autorisés sur l’ordinateur ne peut s’en charger.
       *[other] Aucun des programmes autorisés sur { $computer } ne peut s’en charger.
    }
    .help = Vérifiez que « { -model-runner } » est en marche et regardez dans les réglages de « { -ai-model-routing } » quels programmes sont autorisés.
runner_update_needed = Le programme qui exécute ce modèle est trop ancien pour le contrôle des dépenses, donc rien n’a été envoyé.
    .help = Regardez s’il y a des mises à jour.
settings_check_failed = L’un des réglages de « { -ai-model-routing } » n’est pas valable.
    .help = Cette commande indique lequel.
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
settings_unreadable = « { -ai-model-routing } » n’a pas pu lire son fichier de réglages.
    .help = Vérifiez que le fichier est à sa place et peut être ouvert. Si « { -ai-model-routing } » fonctionne déjà, ses derniers réglages valables restent en vigueur.
spending_approval_pending = Cette demande nécessitait l’autorisation de dépenser plus.
    .help = Vérifiez si l’approbation attend toujours votre réponse.
spending_check_refused = Le contrôle des dépenses n’a pas autorisé cette demande.
    .help = Vérifiez les réglages de dépenses.
spending_declined = Vous n’avez pas autorisé la dépense liée à cette demande.
spending_limit = { $until ->
        [missing] Une limite de dépenses empêche cette demande.
       *[other] Une limite de dépenses empêche cette demande. Début de la prochaine période : { $until }.
    }
    .help = Vérifiez la limite ou attendez la prochaine période de dépenses.
spending_placement_changed = Le prix ou la clé a changé après la vérification de la limite de dépenses, donc rien n’a été envoyé.
    .help = Envoyez à nouveau votre message. La limite sera vérifiée une nouvelle fois.
spending_totals_unavailable = Les dépenses sur d’autres ordinateurs n’ont pas pu être vérifiées.
    .help = Vérifiez la connexion de ces ordinateurs.
spending_tracker_update_needed = La version de « { -spending-tracker } » est trop ancienne pour vérifier cette demande, donc rien n’a été envoyé.
    .help = Regardez s’il y a des mises à jour.
task_missing = « { -ai-model-routing } » ne sait pas à quoi cela sert, donc aucun modèle n’a été choisi. L’erreur vient de nous, pas de vous.
    .help = Réessayez dans un instant. Si cela continue, envoyez un rapport de diagnostic pour que la cause puisse être trouvée.
task_not_allowed = Une partie de { -cortexkit } a demandé un modèle pour quelque chose qui ne la concerne pas, donc elle n’en a pas reçu. L’erreur vient de nous, pas de vous.
    .help = Envoyez un rapport de diagnostic pour que la cause puisse être trouvée.
unrelated_journal = { $file ->
        [history] L’historique de « { -ai-model-routing } » n’a pas pu être vérifié, car un fichier laissé par une autre base de données l’empêche.
        [store] La base de données de « { -ai-model-routing } » n’a pas pu être vérifiée, car un fichier laissé par une autre base de données l’empêche.
       *[other] Une base de données de « { -ai-model-routing } » n’a pas pu être vérifiée, car un fichier laissé par une autre base de données l’empêche.
    }
    .help = « { -ai-model-routing } » mettra ce fichier de côté automatiquement au prochain démarrage.
usage_check_failed = Une erreur s’est produite dans « { -ai-model-routing } », les limites d’utilisation ne peuvent donc pas être lues.
    .help = Redémarrez « { -ai-model-routing } ».
usage_stale = « { -ai-model-routing } » n’a pas reçu de nouveaux chiffres de « { -usage-limits } » depuis plus de 15 minutes.
    .help = Des modèles sont toujours choisis, mais ce qu’il reste d’une limite n’est peut-être pas connu.
usage_unreachable = « { -ai-model-routing } » n’a pas pu obtenir les derniers chiffres de « { -usage-limits } ».
    .help = Un nouvel essai se fera automatiquement.
