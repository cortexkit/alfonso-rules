plan_used_up = { $window ->
        [missing] { $provider ->
                [missing] La limite de votre abonnement est atteinte.
               *[other] La limite de votre abonnement { $provider } est atteinte pour l’instant.
            }
        [five_hour] { $provider ->
                [missing] La limite de cinq heures de votre abonnement est atteinte.
               *[other] La limite de cinq heures de votre abonnement { $provider } est atteinte.
            }
        [seven_day] { $provider ->
                [missing] La limite hebdomadaire de votre abonnement est atteinte.
               *[other] La limite hebdomadaire de votre abonnement { $provider } est atteinte.
            }
        [monthly] { $provider ->
                [missing] La limite mensuelle de votre abonnement est atteinte.
               *[other] La limite mensuelle de votre abonnement { $provider } est atteinte.
            }
       *[other] { $provider ->
                [missing] La limite de votre abonnement est atteinte.
               *[other] La limite de votre abonnement { $provider } est atteinte pour l’instant.
            }
    }
    .help = { $until ->
        [missing] Attendez la réinitialisation ou choisissez un modèle d’un autre abonnement.
       *[other] Il sera à nouveau utilisable à ce moment : { $until }. D’ici là, vous pouvez choisir un modèle d’un autre abonnement.
    }
waits_for_plan = { $provider ->
        [missing] La limite de votre abonnement est atteinte. Cela continuera tout seul après la réinitialisation.
       *[other] La limite de votre abonnement { $provider } est atteinte. Cela continuera tout seul après la réinitialisation.
    }
    .help = { $until ->
        [missing] Vous pouvez aussi choisir un modèle d’un autre abonnement.
       *[other] La réinitialisation aura lieu à ce moment : { $until }. Vous pouvez aussi choisir un modèle d’un autre abonnement.
    }
sign_in_ended = { $provider ->
        [missing] La session pour ce modèle n’est plus valable.
       *[other] Votre session { $provider } n’est plus valable.
    }
    .help = Reconnectez-vous.
waits_for_sign_in = { $provider ->
        [missing] La session pour ce modèle n’est plus valable. Cela continuera tout seul après votre reconnexion.
       *[other] Votre session { $provider } n’est plus valable. Cela continuera tout seul après votre reconnexion.
    }
key_refused = { $company ->
        [missing] La clé pour ce modèle n’est pas acceptée.
       *[other] { $company } n’accepte pas votre clé.
    }
    .help = Enregistrez une nouvelle clé.
no_sign_in = Il n’y a ni session ni clé pour { $provider }.
    .help = Ajoutez-en une ou choisissez un modèle pour lequel vous avez déjà une session.
credit_used_up = { $company ->
        [missing] Le crédit de cette clé est épuisé.
       *[other] Votre crédit chez { $company } est épuisé.
    }
    .help = { $company ->
        [missing] Rechargez-le ou choisissez un autre modèle.
       *[other] Rechargez-le là-bas ou choisissez un autre modèle.
    }
access_ended = { $company ->
        [missing] Ce compte n’a plus le droit d’utiliser le modèle.
       *[other] { $company } a mis fin à l’accès de ce compte.
    }
    .help = { $company ->
        [missing] Seul le fournisseur de ce modèle peut changer cela. En attendant, choisissez un autre modèle.
       *[other] Seul { $company } peut changer cela. En attendant, choisissez un autre modèle.
    }
places_taken = Ce modèle écrit trop de réponses en même temps, donc celle-ci n’a pas pu commencer.
    .help = Réessayez quand l’une d’elles sera terminée.
waits_for_place = Ce modèle écrit trop de réponses en même temps. Cela continuera tout seul dès qu’une place sera libre.
no_account_yet = Aucun compte n’a été trouvé à temps pour cette réponse.
    .help = Réessayez dans un instant.
waits_for_account = Aucun compte n’est encore libre. Cela continuera tout seul dès qu’il y en aura un.
no_account_fits = { $provider ->
        [missing] Aucun de vos comptes ne peut utiliser ce modèle.
       *[other] Aucun de vos comptes { $provider } ne peut utiliser ce modèle.
    }
    .help = Choisissez un autre modèle ou ajoutez un compte qui y a accès.
spending_limit = Votre limite de dépenses est atteinte.
    .help = { $until ->
        [missing] Augmentez la limite ou attendez qu’elle reparte à zéro.
       *[other] Augmentez la limite ou attendez qu’elle reparte à zéro : { $until }.
    }
spending_approval_pending = Votre réponse à la question sur la limite de dépenses est attendue.
spending_placement_changed = Le prix ou la clé a changé après la vérification de la limite de dépenses, donc rien n’a été envoyé.
    .help = Envoyez à nouveau votre message. La limite sera vérifiée une nouvelle fois.
spending_check_away = Cela coûte de l’argent et « { -spending-tracker } » ne répond pas, donc rien n’est encore envoyé. Un nouvel essai se fera automatiquement.

model_missing = { $computer ->
        [here] { $model } n’est pas disponible ici.
        [unnamed] { $model } n’est pas disponible sur l’ordinateur.
       *[other] { $model } n’est pas disponible sur { $computer }.
    }
    .help = Choisissez un autre modèle.
model_retired = { $company ->
        [missing] { $model } n’est plus proposé.
       *[other] { $company } ne propose plus { $model }.
    }
    .help = Choisissez un autre modèle.
model_list_waits = La liste des modèles ne peut pas être vérifiée en ce moment, donc rien de nouveau ne commence. Cela continuera tout seul.
model_list_changed = La liste des modèles a été remplacée pendant l’écriture de cette réponse, donc la réponse a été interrompue.
    .help = Reposez votre question.
spending_unsettled = « { -spending-tracker } » additionne encore ce que vous avez dépensé jusqu’ici. Vos limites ne peuvent donc pas encore être vérifiées.
    .help = Réessayez dans une minute.
replaced_send_unproven = On ne sait pas si le modèle a reçu le premier message. Le message ne sera pas renvoyé automatiquement.
    .help = Vérifiez la discussion. Si vous ne voyez pas de réponse, renvoyez le message.
selection_changed = Le modèle a encore changé avant l’envoi. Le message n’a pas été envoyé.
    .help = Renvoyez le message pour utiliser le modèle sélectionné maintenant.
speed_not_available = { $model ->
        [missing] Ce modèle ne peut pas fonctionner à la vitesse choisie.
       *[other] { $model } ne peut pas fonctionner à la vitesse choisie.
    }
    .help = Choisissez une autre vitesse.
effort_not_available = { $model ->
        [missing] Ce modèle ne propose pas le niveau de réflexion choisi.
       *[other] { $model } ne propose pas le niveau de réflexion choisi.
    }
    .help = Choisissez un autre niveau.
provider_busy = { $company ->
        [missing] Le fournisseur de ce modèle reçoit trop de demandes en ce moment.
       *[other] { $company } reçoit trop de demandes en ce moment.
    }
    .help = Réessayez dans quelques minutes ou choisissez un autre modèle.
provider_has_a_fault = { $company ->
        [missing] Le fournisseur de ce modèle a un problème.
       *[other] { $company } a un problème.
    }
    .help = Réessayez plus tard ou choisissez un autre modèle.
provider_silent = { $company ->
        [missing] Le modèle a mis trop de temps à répondre.
       *[other] { $company } a mis trop de temps à répondre.
    }
    .help = Réessayez ou choisissez un autre modèle.
provider_unreachable = { $company ->
        [missing] Le fournisseur de ce modèle n’est pas joignable.
       *[other] { $company } n’est pas joignable.
    }
    .help = { $computer ->
        [here] Vérifiez la connexion à internet de cet ordinateur.
        [unnamed] Vérifiez la connexion à internet de l’ordinateur.
       *[other] Vérifiez la connexion à internet de { $computer }.
    }
no_network = { $computer ->
        [here] Cet ordinateur n’a pas de connexion à internet. Cela continuera tout seul dès qu’elle sera rétablie.
        [unnamed] L’ordinateur n’a pas de connexion à internet. Cela continuera tout seul dès qu’elle sera rétablie.
       *[other] { $computer } n’a pas de connexion à internet. Cela continuera tout seul dès qu’elle sera rétablie.
    }
provider_refused = { $company ->
        [missing] Le fournisseur de ce modèle a refusé la demande.
       *[other] { $company } a refusé la demande.
    }
    .help = Réessayez ou choisissez un autre modèle.
content_refused = { $about ->
        [missing] { $company ->
                [missing] Les règles de ce modèle ont arrêté la réponse.
               *[other] { $company } a arrêté la réponse à cause de ses règles.
            }
        [security] { $company ->
                [missing] Les règles de ce modèle sur la sécurité informatique ont arrêté la réponse.
               *[other] { $company } a arrêté la réponse à cause de ses règles sur la sécurité informatique.
            }
        [biology] { $company ->
                [missing] Les règles de ce modèle sur la biologie ont arrêté la réponse.
               *[other] { $company } a arrêté la réponse à cause de ses règles sur la biologie.
            }
       *[other] { $company ->
                [missing] Les règles de ce modèle ont arrêté la réponse.
               *[other] { $company } a arrêté la réponse à cause de ses règles.
            }
    }
    .help = Dites-le autrement ou choisissez un autre modèle.

chat_too_long = { $model ->
        [missing] Cette discussion est trop longue pour le modèle.
       *[other] Cette discussion est trop longue pour { $model }.
    }
    .help = Choisissez un modèle qui peut en lire plus ou commencez une nouvelle discussion.
chat_at_its_ceiling = Cette discussion a atteint la longueur qui lui est fixée.
    .help = Commencez une nouvelle discussion.
answer_too_long = La réponse a atteint sa longueur maximale, donc elle s’interrompt.
    .help = Demandez la suite.
too_much_attached = { $limit ->
        [missing] Il y a trop d’images ou de fichiers pour une seule demande.
        [0] Il y a trop d’images ou de fichiers pour une seule demande.
        [1] Le modèle n’accepte qu’une image ou un fichier à la fois.
       *[other] Il y a trop d’images ou de fichiers pour une seule demande. Le modèle en accepte { $limit } au maximum à la fois.
    }
    .help = Envoyez-en moins ou commencez une nouvelle discussion.
file_kind_not_read = { $kind ->
        [missing] Ce modèle ne peut pas lire ce type de fichier.
        [picture] Ce modèle ne peut pas voir les images.
        [pdf] Ce modèle ne peut pas lire les PDF.
        [sound] Ce modèle ne peut pas écouter les enregistrements.
        [video] Ce modèle ne peut pas regarder les vidéos.
       *[other] Ce modèle ne peut pas lire ce type de fichier.
    }
    .help = Choisissez un autre modèle ou envoyez le message sans le fichier.
file_too_large = { $limit ->
        [missing] { $size ->
                [missing] Ce fichier est trop volumineux.
               *[other] Ce fichier est trop volumineux. Taille : { $size }.
            }
       *[other] { $size ->
                [missing] Ce fichier est trop volumineux. Taille maximale : { $limit }.
               *[other] Ce fichier est trop volumineux. Taille : { $size }. Taille maximale : { $limit }.
            }
    }
    .help = Envoyez-en un plus petit.
file_unreadable = Un fichier de cette discussion ne peut plus être lu.
    .help = Envoyez à nouveau le fichier.
message_too_long = { $limit ->
        [missing] Ce message est trop long.
       *[other] Ce message est trop long. Taille maximale : { $limit }.
    }
    .help = Envoyez-en un plus court ou mettez le texte dans un fichier.

chat_moving = Cette discussion est en cours de déplacement.
    .help = Envoyez à nouveau votre message quand elle sera arrivée.
chat_elsewhere = { $place ->
        [missing] Cette discussion se trouve maintenant sur un autre de vos ordinateurs.
        [unnamed] Cette discussion se trouve maintenant sur un autre de vos ordinateurs.
       *[other] Cette discussion se trouve maintenant sur { $place }.
    }
chat_switched = { $program ->
        [missing] Cette discussion se trouve maintenant dans un autre programme.
       *[other] Cette discussion se trouve maintenant dans { $program }.
    }
    .help = Rouvrez-la pour voir les messages les plus récents.
chat_deleted = Cette discussion n’est plus conservée.
message_expired = Ce message a attendu plus longtemps que permis, donc il n’a pas été envoyé.
chat_on_hold = Cette discussion est en pause. Votre message attend la fin de la pause.
chat_at_work = Une réponse est en préparation dans cette discussion. Ce que vous voulez faire n’est possible que quand elle est au repos.
    .help = Attendez la réponse ou arrêtez-la.
chat_without_fonso = { $computer ->
        [here] Personne ne s’occupe de cette discussion sur cet ordinateur.
        [unnamed] Personne ne s’occupe de cette discussion sur l’ordinateur.
       *[other] Personne ne s’occupe de cette discussion sur { $computer }.
    }
    .help = Confiez-la d’abord à un Fonso.
folder_missing = Le dossier du projet est introuvable : { $folder }.
    .help = Remettez-le en place, branchez le disque sur lequel il se trouve ou choisissez un autre dossier.
message_withdrawn = Ce message a été retiré avant d’être lu.
message_already_started = Il est trop tard pour modifier ce message. Il a déjà reçu une réponse ou il est en route.
message_not_delivered = { $program ->
        [missing] Ce message n’est pas arrivé au modèle.
       *[other] Ce message n’est pas arrivé à { $program }.
    }
    .help = Envoyez-le à nouveau.
message_uncertain = On ne sait pas si ce message est arrivé. Il ne sera pas renvoyé automatiquement.
    .help = Regardez la discussion avant de l’envoyer à nouveau.

program_not_there = { $computer ->
        [here] Cette discussion utilise { $program }, qui n’est pas installé sur cet ordinateur.
        [unnamed] Cette discussion utilise { $program }, qui n’est pas installé sur l’ordinateur.
       *[other] Cette discussion utilise { $program }, qui n’est pas installé sur { $computer }.
    }
    .help = Installez-le, puis envoyez à nouveau votre message.
program_off = Cette discussion utilise { $program }, qui est désactivé.
    .help = Activez-le, puis envoyez à nouveau votre message.
program_not_allowed = Les règles de votre entreprise n’autorisent pas { $program } pour cette discussion.
    .help = Demandez à la personne qui gère l’ordinateur ou commencez une discussion dans un autre programme.
program_broken = Cette discussion utilise { $program }, qui ne démarre pas.
    .help = Laissez { -cortexkit } se vérifier lui-même. Il vous dira ce qui ne va pas.
program_starting = { $program ->
        [missing] Le programme utilisé par cette discussion démarre. Cela continuera tout seul.
       *[other] { $program } démarre. Cela continuera tout seul.
    }
program_ended = { $program ->
        [missing] Le programme utilisé par cette discussion s’est arrêté au milieu de la réponse.
       *[other] { $program } s’est arrêté au milieu de la réponse.
    }
    .help = Regardez ce qui est déjà là, puis demandez la suite.
part_not_answering = « { $part } » ne répond pas, et cette discussion en a besoin.
    .help = Réessayez dans un instant. Si cela continue, laissez { -cortexkit } se vérifier lui-même.
part_refused = « { $part } » a refusé quelque chose dont cette discussion a besoin.
    .help = Réessayez dans un instant. Si cela continue, laissez { -cortexkit } se vérifier lui-même.
memory_unavailable = Les messages précédents de cette discussion n’ont pas pu être préparés, donc la réponse a été interrompue.
    .help = Réessayez dans un instant. Si cela continue, laissez { -cortexkit } se vérifier lui-même.
restarting = { -cortexkit } redémarre. Cela continuera tout seul après le redémarrage.
cut_by_restart = Un redémarrage a coupé cette réponse, et elle n’a pas pu être reprise.
    .help = Regardez ce qui est déjà là, puis demandez la suite.
repeats_itself = { $tool ->
        [missing] Le modèle a répété sans cesse la même étape, donc la réponse a été arrêtée.
       *[other] Le modèle a utilisé { $tool } sans cesse de la même façon, donc la réponse a été arrêtée.
    }
    .help = Dites autrement ce que vous voulez.
steps_used_up = { $limit ->
        [missing] La réponse a atteint le nombre d’étapes qui lui est fixé.
        [0] La réponse a atteint le nombre d’étapes qui lui est fixé.
        [1] La réponse a fait la seule étape qui lui est fixée.
        [many] La réponse a atteint les { $limit } d’étapes qui lui sont fixées.
       *[other] La réponse a atteint les { $limit } étapes qui lui sont fixées.
    }
    .help = Demandez la suite.
time_used_up = La réponse a épuisé le temps qui lui est fixé.
    .help = Demandez la suite.
stop_not_finished = { $chats ->
        [missing] Tout n’a pas encore pu être arrêté.
        [0] Des discussions n’ont pas encore pu être arrêtées.
        [1] Une discussion n’a pas encore pu être arrêtée.
        [many] { $chats } de discussions n’ont pas encore pu être arrêtées.
       *[other] { $chats } discussions n’ont pas encore pu être arrêtées.
    }
    .help = Appuyez encore une fois sur « Arrêter ».
stop_too_old = Depuis que vous avez appuyé sur « Arrêter », quelque chose de plus récent a commencé, et cela se poursuit.
    .help = Appuyez à nouveau sur « Arrêter » pour y mettre fin aussi.
work_ended = Le travail dont cela faisait partie est terminé, donc cela s’est arrêté aussi.
tool_not_run = { $tool ->
        [missing] L’outil n’a pas été utilisé.
       *[other] { $tool } n’a pas été utilisé.
    }
tool_uncertain = { $tool ->
        [missing] On ne sait pas si l’outil a fait son travail.
       *[other] On ne sait pas si { $tool } a fait son travail.
    }
    .help = Regardez le résultat avant que cela soit refait.
newer_part_needed = { $part ->
        [missing] Une partie de { -cortexkit } est trop ancienne pour cela.
       *[other] La version de « { $part } » est trop ancienne pour cela.
    }
    .help = Installez les mises à jour.
runner_fault = Un problème est survenu dans { -cortexkit }.
    .help = Réessayez. Si cela se reproduit, laissez { -cortexkit } se vérifier lui-même.
