busy = « { -local-ai-engine } » a trop à faire en ce moment.
    .help = Réessayez dans un instant.
could_not_start = « { -local-ai-engine } » ne peut pas démarrer.
    .help = Un nouvel essai se fera automatiquement. Si cela n’aide pas, laissez { -cortexkit } se vérifier lui-même.
data_from_newer_version = Une version plus récente de « { -local-ai-engine } » a déjà modifié ses données, donc celle-ci ne peut pas démarrer.
    .help = Mettez { -cortexkit } à jour.
data_in_use = « { -local-ai-engine } » ne peut pas démarrer, car un autre programme utilise ses données.
    .help = Un nouvel essai se fera automatiquement. Si cela continue, redémarrez l’ordinateur.
data_replaced = La base de données de « { -local-ai-engine } » était endommagée et a été remplacée.
    .help = Vous n’avez rien à faire : vos modèles téléchargés ont été retrouvés. Si cela se reproduit, faites vérifier le disque.
data_unusable = « { -local-ai-engine } » ne peut pas démarrer, car sa base de données ne peut pas être utilisée.
    .help = Vérifiez que votre compte utilisateur peut modifier les fichiers de { -cortexkit } et que le disque fonctionne. Un nouvel essai se fera automatiquement.
disk_full = « { -local-ai-engine } » ne peut pas démarrer, car le disque est plein.
    .help = Libérez de la place. Le démarrage se fera ensuite automatiquement.
download_certificate_refused = { $computer ->
        [here] Cet ordinateur ne fait pas confiance au certificat reçu pendant le téléchargement de { $model }.
        [unnamed] L’ordinateur ne fait pas confiance au certificat reçu pendant le téléchargement de { $model }.
       *[other] { $computer } ne fait pas confiance au certificat reçu pendant le téléchargement de { $model }.
    }
    .help = Un réseau d’entreprise peut en être la cause. Demandez à la personne qui gère votre réseau ou téléchargez le modèle sur un autre réseau.
download_damaged = Un fichier de { $model } est arrivé endommagé et a été supprimé.
    .help = Relancez le téléchargement. Ce qui est arrivé en entier est conservé.
download_interrupted = Le téléchargement de { $model } a été interrompu, car « { -local-ai-engine } » a redémarré.
    .help = Relancez-le. Il reprendra là où il s’est arrêté.
download_lost_connection = Le téléchargement de { $model } s’est arrêté, car la connexion à internet échouait sans cesse.
    .help = Relancez-le quand la connexion sera meilleure. Il reprendra là où il s’est arrêté.
download_refused = { $status ->
        [missing] Le site qui propose { $model } a refusé le téléchargement.
       *[other] Le site qui propose { $model } a refusé le téléchargement ({ $status }).
    }
    .help = Réessayez plus tard. Le téléchargement reprendra là où il s’est arrêté.
engine_part_missing = { $computer ->
        [here] Une partie de « { -local-ai-engine } » manque sur cet ordinateur, donc certains modèles, ou tous, ne peuvent pas fonctionner.
        [unnamed] Une partie de « { -local-ai-engine } » manque sur l’ordinateur, donc certains modèles, ou tous, ne peuvent pas fonctionner.
       *[other] Une partie de « { -local-ai-engine } » manque sur { $computer }, donc certains modèles, ou tous, ne peuvent pas fonctionner.
    }
    .help = Laissez { -cortexkit } installer la partie manquante.
gpu_check_failed = Le pilote graphique n’a pas répondu, donc « { -local-ai-engine } » ne peut pas utiliser la carte graphique.
    .help = Redémarrez l’ordinateur. Si cela se reproduit, mettez le pilote graphique à jour.
gpu_driver_old = Le pilote NVIDIA est trop ancien pour « { -local-ai-engine } ».
    .help = Installez la version { $needed } ou une plus récente.
gpu_restart_needed = Le pilote NVIDIA a été mis à jour, mais l’ordinateur n’a pas été redémarré depuis.
    .help = Redémarrez l’ordinateur.
memory_full = { $model ->
        [missing] { $memory ->
                [missing] Il n’y a plus de mémoire libre pour le modèle en ce moment.
                [graphics] La carte graphique n’a pas de place pour le modèle en ce moment.
                [computer] { $computer ->
                        [here] Cet ordinateur n’a plus de mémoire libre pour le modèle en ce moment.
                        [unnamed] L’ordinateur n’a plus de mémoire libre pour le modèle en ce moment.
                       *[other] { $computer } n’a plus de mémoire libre pour le modèle en ce moment.
                    }
               *[other] Il n’y a plus de mémoire libre pour le modèle en ce moment.
            }
       *[other] { $memory ->
                [missing] Il n’y a plus de mémoire libre pour { $model } en ce moment.
                [graphics] La carte graphique n’a pas de place pour { $model } en ce moment.
                [computer] { $computer ->
                        [here] Cet ordinateur n’a plus de mémoire libre pour { $model } en ce moment.
                        [unnamed] L’ordinateur n’a plus de mémoire libre pour { $model } en ce moment.
                       *[other] { $computer } n’a plus de mémoire libre pour { $model } en ce moment.
                    }
               *[other] Il n’y a plus de mémoire libre pour { $model } en ce moment.
            }
    }
    .help = Fermez un programme qui utilise beaucoup de mémoire, comme un jeu, puis réessayez.
model_check_failed = { $computer ->
        [here] { $model } a donné de mauvais résultats lors d’un test sur cet ordinateur, donc il n’est pas utilisé ici.
        [unnamed] { $model } a donné de mauvais résultats lors d’un test sur l’ordinateur, donc il n’y est pas utilisé.
       *[other] { $model } a donné de mauvais résultats lors d’un test sur { $computer }, donc il n’y est pas utilisé.
    }
    .help = Retirez le modèle et téléchargez-le à nouveau. Si cela n’aide pas, choisissez-en un autre.
model_downloading = { $model } est encore en cours de téléchargement.
model_getting_ready = { $model ->
        [missing] Le modèle est encore en préparation.
       *[other] { $model } est encore en préparation.
    }
    .help = { $left ->
        [missing] Réessayez dans un instant.
       *[other] Il faut encore environ { $left }. Réessayez ensuite.
    }
model_in_use = { $model } est utilisé en ce moment.
    .help = Réessayez quand le travail avec ce modèle sera terminé.
model_not_downloaded = { $computer ->
        [here] { $model } n’est pas encore sur cet ordinateur.
        [unnamed] { $model } n’est pas encore sur l’ordinateur.
       *[other] { $model } n’est pas encore sur { $computer }.
    }
    .help = Téléchargez d’abord ce modèle.
model_paused = { $until ->
        [missing] Les modèles du Neural Engine sont en pause.
       *[other] Les modèles du Neural Engine sont en pause jusqu’à ce moment : { $until }.
    }
    .help = La pause se terminera automatiquement.
model_resting = { $model ->
        [missing] Le modèle a planté deux fois de suite et fait maintenant une pause.
       *[other] { $model } a planté deux fois de suite et fait maintenant une pause.
    }
    .help = { $until ->
        [missing] Vous pourrez l’utiliser à nouveau après dix minutes.
       *[other] Vous pourrez l’utiliser à nouveau à partir de ce moment : { $until }.
    }
model_too_big = { $memory ->
        [missing] { $model } a besoin de plus de mémoire qu’il n’y en a.
        [graphics] { $model } a besoin de plus de mémoire que n’en a la carte graphique.
        [computer] { $computer ->
                [here] { $model } a besoin de plus de mémoire que n’en a cet ordinateur.
                [unnamed] { $model } a besoin de plus de mémoire que n’en a l’ordinateur.
               *[other] { $model } a besoin de plus de mémoire que n’en a { $computer }.
            }
       *[other] { $model } a besoin de plus de mémoire qu’il n’y en a.
    }
    .help = Choisissez un modèle plus petit.
model_unknown = « { -local-ai-engine } » ne connaît aucun modèle nommé { $asked_for }.
    .help = Choisissez-en un autre.
models_folder_unusable = « { -local-ai-engine } » ne peut pas démarrer, car le dossier de ses modèles ne peut pas être utilisé.
    .help = Vérifiez que le disque où il se trouve est connecté et que votre compte utilisateur peut modifier ce dossier. Un nouvel essai se fera automatiquement.
no_model_for_task = { $task ->
        [ranking] { $computer ->
                [here] Cet ordinateur n’a pas encore de modèle qui classe les résultats de recherche.
                [unnamed] L’ordinateur n’a pas encore de modèle qui classe les résultats de recherche.
               *[other] { $computer } n’a pas encore de modèle qui classe les résultats de recherche.
            }
        [search] { $computer ->
                [here] Cet ordinateur n’a pas encore de modèle pour la recherche par le sens.
                [unnamed] L’ordinateur n’a pas encore de modèle pour la recherche par le sens.
               *[other] { $computer } n’a pas encore de modèle pour la recherche par le sens.
            }
       *[other] { $computer ->
                [here] Cet ordinateur n’a pas encore de modèle pour cela.
                [unnamed] L’ordinateur n’a pas encore de modèle pour cela.
               *[other] { $computer } n’a pas encore de modèle pour cela.
            }
    }
    .help = Téléchargez-en d’abord un.
no_room_for_model = Il n’y a pas assez de place sur le disque pour { $model }.
    .help = { $needed ->
        [missing] Libérez de la place, puis réessayez.
       *[other] { $free ->
                [missing] Il faut { $needed }. Libérez de la place, puis réessayez.
               *[other] Il faut { $needed }, et il reste { $free }. Libérez de la place, puis réessayez.
            }
    }
no_usable_gpu = { $computer ->
        [here] Cet ordinateur n’a pas de carte graphique que « { -local-ai-engine } » puisse utiliser.
        [unnamed] L’ordinateur n’a pas de carte graphique que « { -local-ai-engine } » puisse utiliser.
       *[other] { $computer } n’a pas de carte graphique que « { -local-ai-engine } » puisse utiliser.
    }
    .help = S’il en a une de NVIDIA, d’AMD ou d’Intel, installez son pilote le plus récent.
recordings_folder_unusable = « { -local-ai-engine } » ne peut pas démarrer, car son dossier d’enregistrements ne peut pas être utilisé.
    .help = Vérifiez que votre compte utilisateur peut modifier les fichiers de { -cortexkit } et que le disque fonctionne. Un nouvel essai se fera automatiquement.
text_too_long = Ce texte est trop long pour le modèle.
    .help = Utilisez-en un plus court.
took_too_long = « { -local-ai-engine } » n’a pas répondu à temps.
    .help = Réessayez. C’est plus rapide quand l’ordinateur a moins à faire.
work_crashed = Le modèle a planté pendant ce travail.
    .help = Réessayez. Si cela échoue à chaque fois, ce texte ou cet enregistrement en est la cause.
work_interrupted = « { -local-ai-engine } » a redémarré avant que ce soit terminé.
    .help = Relancez ce travail.
