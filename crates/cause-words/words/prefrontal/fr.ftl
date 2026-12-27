answer_empty = La réponse est vide.
    .help = Écrivez quelque chose ou choisissez l’une des réponses.
answer_without_pictures = La réponse à cette question ne peut pas contenir d’images.
    .help = Envoyez-la sans images.
app_mixes_up_skills = Deux compétences portent le même nom, et cette application ne peut pas savoir laquelle vous voulez.
    .help = Mettez l’application à jour.
app_repeated_wrongly = L’application a envoyé cela deux fois avec un contenu différent.
    .help = Réessayez.
app_too_old_for_change = Cette application est trop ancienne pour cette modification.
    .help = Mettez l’application à jour, puis réessayez.
asker_gone = Le travail qui posait cette question est terminé, donc votre réponse ne peut plus lui parvenir.
    .help = Si c’est encore important, dites-le au Fonso dans sa discussion.
automation_being_set_up = Cette automatisation est encore en cours de configuration.
    .help = Regardez à nouveau dans un instant.
automation_change_open = Votre modification est enregistrée, mais l’automatisation n’est pas encore configurée.
    .help = Regardez à nouveau dans un instant.
automation_conflict = Une automatisation est en pause, car deux de ses versions se contredisent.
automation_needs_own_change = Cette automatisation ne peut pas être activée en même temps que d’autres modifications.
    .help = Activez-la d’abord, puis modifiez le reste.
automation_not_installed = { $computer ->
        [here] Cette automatisation n’est pas installée sur cet ordinateur.
        [unnamed] Cette automatisation n’est pas installée sur l’ordinateur.
       *[other] Cette automatisation n’est pas installée sur { $computer }.
    }
    .help = Installez-la d’abord.
automation_not_possible_here = { $computer ->
        [here] Cette automatisation ne peut pas fonctionner sur cet ordinateur, car il lui manque quelque chose.
        [unnamed] Cette automatisation ne peut pas fonctionner sur l’ordinateur, car il lui manque quelque chose.
       *[other] Cette automatisation ne peut pas fonctionner sur { $computer }, car il lui manque quelque chose.
    }
automation_refused = Cette automatisation n’a pas pu être activée.
background_work_failing = Certains travaux réguliers de « { -agent-coordination } » en arrière-plan échouent sans cesse. Un nouvel essai se fera automatiquement.
    .help = Si cela continue, laissez { -cortexkit } se vérifier lui-même.
bus_unreachable = « { -agent-coordination } » n’arrive pas à joindre le { -message-bus }, donc les applications et vos autres ordinateurs affichent peut-être des informations anciennes.
    .help = Si cela continue, laissez { -cortexkit } se vérifier lui-même.
change_not_confirmed = La réponse à « Confirmez que c’est vous » a été non.
change_not_made = Une partie de { -cortexkit } n’était pas joignable, donc rien n’a été modifié.
    .help = Réessayez.
change_unknown = On ne sait pas encore si cette modification a été faite.
    .help = Regardez à nouveau dans une minute, avant de réessayer.
chat_already_here = L’une de ces discussions a déjà été importée.
    .help = Laissez-la de côté, puis réessayez.
chat_module_unusable = « { $module } » est autorisé à regarder dans vos discussions, mais il ne peut pas le faire dans celle-ci, donc la discussion n’a pas démarré.
    .help = Mettez « { $module } » à jour ou désactivez-le.
chat_state_unreadable = Des messages pour un Fonso attendent, car son programme n’indique pas s’il est occupé. Ils sont conservés.
chat_was_replaced = Ce Fonso a continué dans une autre discussion, donc rien n’a été modifié.
    .help = Réessayez.
computer_starts_nothing = { $computer ->
        [here] Un autre de vos ordinateurs a remplacé celui-ci, donc rien ne démarre ici.
        [unnamed] Un autre de vos ordinateurs a remplacé l’ordinateur, donc rien n’y démarre.
       *[other] Un autre de vos ordinateurs a remplacé { $computer }, donc rien n’y démarre.
    }
    .help = { $computer ->
        [here] Utilisez vos Fonsos sur l’autre ordinateur, ou gardez celui-ci comme nouvel ordinateur.
        [unnamed] Utilisez vos Fonsos sur l’autre ordinateur, ou gardez celui qui a été remplacé comme nouvel ordinateur.
       *[other] Utilisez vos Fonsos sur l’autre ordinateur, ou gardez { $computer } comme nouvel ordinateur.
    }
confirmation_not_ready = « Confirmez que c’est vous » ne peut pas encore s’afficher.
    .help = Réessayez dans un instant.
data_check_unfinished = « { -agent-coordination } » n’a pas pu terminer la vérification de ses données. Cela ne veut pas dire qu’elles ont un problème.
delivery_not_possible = Le Fonso ne peut pas recevoir cela de cette manière.
    .help = Choisissez une autre manière.
file_changed_meanwhile = Ce fichier a changé pendant son ouverture.
    .help = Ouvrez-le à nouveau.
file_not_picture = Une réponse ne peut être accompagnée que d’images.
    .help = Choisissez une image PNG, JPEG, GIF ou WebP.
file_too_large = Ce fichier dépasse { $most }.
    .help = Choisissez-en un plus petit.
finished_work_waiting = Des tâches terminées attendent d’être enregistrées. Leurs résultats sont conservés.
first_message_unknown = On ne sait pas encore si votre premier message est arrivé.
    .help = Dans une minute, regardez si la discussion rapide est là, avant de le renvoyer.
folder_not_approved = { $folder ->
        [missing] Ce dossier n’est pas approuvé pour le projet.
       *[other] Le dossier { $folder } n’est pas approuvé pour le projet.
    }
    .help = Approuvez-le dans le projet ou choisissez-en un autre.
folder_not_found = { $folder ->
        [missing] Ce dossier n’est pas là.
       *[other] Le dossier { $folder } n’est pas là.
    }
    .help = Choisissez-en un autre.
folder_not_readable = { $folder ->
        [missing] Ce dossier ne peut pas être ouvert.
       *[other] Le dossier { $folder } ne peut pas être ouvert.
    }
    .help = { $computer ->
        [here] Si cet ordinateur demande si { -cortexkit } peut l’ouvrir, autorisez-le. Puis réessayez.
        [unnamed] Si l’ordinateur demande si { -cortexkit } peut l’ouvrir, autorisez-le là-bas. Puis réessayez.
       *[other] Si { $computer } demande si { -cortexkit } peut l’ouvrir, autorisez-le là-bas. Puis réessayez.
    }
folder_too_broad = C’est tout votre disque ou tout votre dossier personnel.
    .help = Choisissez un dossier à l’intérieur.
fonso_archived = { $fonso ->
        [unnamed] Ce Fonso est archivé.
       *[other] Le Fonso { $fonso } est archivé.
    }
    .help = Faites d’abord revenir ce Fonso.
fonso_data_moving = Ce Fonso est en cours de déplacement vers un autre ordinateur.
    .help = Réessayez dans quelques secondes.
fonso_gone = { $computer ->
        [here] Ce Fonso n’est plus sur cet ordinateur.
        [unnamed] Ce Fonso n’est plus sur l’ordinateur.
       *[other] Ce Fonso n’est plus sur { $computer }.
    }
fonso_has_reports = D’autres Fonsos dépendent encore de celui-ci.
    .help = Faites-les d’abord dépendre de quelqu’un d’autre.
fonso_moved_away = Ce Fonso a été déplacé vers un autre ordinateur.
    .help = Faites la modification là-bas.
fonso_moving = { $fonso ->
        [unnamed] Ce Fonso est en cours de déplacement vers un autre ordinateur.
       *[other] { $fonso } est en cours de déplacement vers un autre ordinateur.
    }
    .help = Faites la modification après le déplacement.
fonso_on_other_computer = { $on ->
        [missing] { $fonso ->
                [unnamed] Ce Fonso travaille sur un autre ordinateur.
               *[other] { $fonso } travaille sur un autre ordinateur.
            }
        [unnamed] { $fonso ->
                [unnamed] Ce Fonso travaille sur un autre ordinateur.
               *[other] { $fonso } travaille sur un autre ordinateur.
            }
       *[other] { $fonso ->
                [unnamed] Ce Fonso travaille sur { $on }.
               *[other] { $fonso } travaille sur { $on }.
            }
    }
    .help = Faites la modification là-bas.
fonso_still_starting = { $fonso ->
        [unnamed] Ce Fonso est encore en cours de préparation.
       *[other] { $fonso } est encore en cours de préparation.
    }
    .help = Réessayez quand ce sera terminé.
form_incomplete = Dans ce formulaire, des réponses manquent ou ne conviennent pas.
    .help = Regardez-les à nouveau.
health_outdated = L’état de « { -agent-coordination } » n’a pas été actualisé depuis un moment, donc il n’est peut-être plus exact.
hire_chat_not_started = La discussion n’a pas pu démarrer.
    .help = { $again ->
        [by_itself] Un nouvel essai se fera automatiquement.
       *[other] Mettez ce Fonso à la retraite, puis recrutez-en un nouveau.
    }
hire_choices_open = Il reste des choix à faire sur cette carte.
    .help = Faites-les, puis approuvez le recrutement.
hire_first_message_unsent = La discussion a démarré, mais son premier message n’a pas pu être envoyé.
    .help = { $again ->
        [by_itself] Un nouvel essai se fera automatiquement.
       *[other] Mettez ce Fonso à la retraite, puis recrutez-en un nouveau.
    }
hire_folder_left_project = Le dossier où ce Fonso démarre n’appartient plus à son projet.
    .help = { $again ->
        [by_itself] Ajoutez-le à nouveau au projet. Un nouvel essai se fera ensuite automatiquement.
       *[other] Ajoutez-le à nouveau au projet. Ensuite, mettez ce Fonso à la retraite et recrutez-en un nouveau.
    }
hire_folder_missing = Le dossier où ce Fonso démarre n’est plus là.
    .help = { $again ->
        [by_itself] Remettez-le en place. Un nouvel essai se fera ensuite automatiquement.
       *[other] Mettez ce Fonso à la retraite, puis recrutez-en un nouveau avec un autre dossier.
    }
hire_folder_not_approved = Le dossier où ce Fonso démarre n’est pas approuvé pour son projet.
    .help = { $again ->
        [by_itself] Approuvez-le dans le projet. Un nouvel essai se fera ensuite automatiquement.
       *[other] Approuvez-le dans le projet. Ensuite, mettez ce Fonso à la retraite et recrutez-en un nouveau.
    }
hire_install_changed = Ce que ce persona installe a changé, donc personne n’a été recruté.
    .help = Demandez que le recrutement vous soit proposé à nouveau, pour voir ce qui est nouveau.
hire_install_expired = Ce recrutement a attendu trop longtemps, donc personne n’a été recruté.
    .help = Demandez qu’il vous soit proposé à nouveau.
hire_install_refused = Ce persona n’a pas pu être installé, donc personne n’a été recruté.
hire_model_not_offered = { $computer ->
        [here] Le modèle de ce Fonso n’est plus disponible sur cet ordinateur.
        [unnamed] Le modèle de ce Fonso n’est plus disponible sur l’ordinateur.
       *[other] Le modèle de ce Fonso n’est plus disponible sur { $computer }.
    }
    .help = { $again ->
        [by_itself] Un nouvel essai se fera automatiquement. Si le modèle ne revient pas, mettez ce Fonso à la retraite, puis recrutez-en un nouveau avec un autre modèle.
       *[other] Mettez ce Fonso à la retraite, puis recrutez-en un nouveau avec un autre modèle.
    }
hire_own_folder_unavailable = Le dossier réservé à ce Fonso ne peut pas être ouvert.
    .help = { $again ->
        [by_itself] Vérifiez que le disque fonctionne et qu’il reste de la place. Un nouvel essai se fera automatiquement.
       *[other] Vérifiez que le disque fonctionne et qu’il reste de la place. Ensuite, mettez ce Fonso à la retraite et recrutez-en un nouveau.
    }
hire_persona_changed = Ce persona a changé après la proposition, donc personne n’a été recruté.
    .help = Demandez que le recrutement vous soit proposé à nouveau, pour voir la nouvelle version.
hire_persona_not_allowed = Un Fonso ne peut pas être recruté avec ce persona.
    .help = Choisissez un persona de { -cortexkit }.
hire_persona_not_ready = Le persona de ce Fonso n’est pas encore prêt.
    .help = { $again ->
        [by_itself] Un nouvel essai se fera automatiquement.
       *[other] Mettez ce Fonso à la retraite, puis recrutez-en un nouveau.
    }
hire_place_not_possible = Un Fonso de ce type ne peut pas être recruté ici.
    .help = Choisissez un autre projet ou un autre espace de travail.
hire_program_busy = Le programme dans lequel a lieu la discussion de ce Fonso est occupé.
    .help = { $again ->
        [by_itself] Un nouvel essai se fera automatiquement.
       *[other] Mettez ce Fonso à la retraite, puis recrutez-en un nouveau.
    }
hire_program_too_old = Le programme dans lequel a lieu la discussion de ce Fonso ne peut pas démarrer de nouvelles discussions.
    .help = { $again ->
        [by_itself] Installez les mises à jour. Un nouvel essai se fera ensuite automatiquement.
       *[other] Installez les mises à jour. Ensuite, mettez ce Fonso à la retraite et recrutez-en un nouveau.
    }
hire_program_unreachable = Le programme dans lequel a lieu la discussion de ce Fonso ne répond pas.
    .help = { $again ->
        [by_itself] Vérifiez que le programme est en marche. Un nouvel essai se fera automatiquement.
       *[other] Mettez ce Fonso à la retraite, puis recrutez-en un nouveau.
    }
hire_proposal_closed = Cette proposition n’est plus ouverte.
hire_publisher_unconfirmed = Ce persona apporte des compétences d’un éditeur que vous n’avez pas encore confirmé, donc personne n’a été recruté.
    .help = Installez d’abord vous-même le persona, pour pouvoir regarder ces compétences.
hire_workspace_folder_elsewhere = { $computer ->
        [here] Le dossier de l’espace de travail n’est pas sur cet ordinateur.
        [unnamed] Le dossier de l’espace de travail n’est pas sur l’ordinateur.
       *[other] Le dossier de l’espace de travail n’est pas sur { $computer }.
    }
    .help = { $computer ->
        [here] { $again ->
                [by_itself] Choisissez un dossier qui se trouve sur cet ordinateur. Un nouvel essai se fera ensuite automatiquement.
               *[other] Choisissez un dossier qui se trouve sur cet ordinateur. Ensuite, mettez ce Fonso à la retraite et recrutez-en un nouveau.
            }
        [unnamed] { $again ->
                [by_itself] Choisissez un dossier qui se trouve sur l’ordinateur. Un nouvel essai se fera ensuite automatiquement.
               *[other] Choisissez un dossier qui se trouve sur l’ordinateur. Ensuite, mettez ce Fonso à la retraite et recrutez-en un nouveau.
            }
       *[other] { $again ->
                [by_itself] Choisissez un dossier qui se trouve sur { $computer }. Un nouvel essai se fera ensuite automatiquement.
               *[other] Choisissez un dossier qui se trouve sur { $computer }. Ensuite, mettez ce Fonso à la retraite et recrutez-en un nouveau.
            }
    }
hire_workspace_folder_not_approved = Le dossier de l’espace de travail n’est pas encore approuvé.
    .help = { $again ->
        [by_itself] Approuvez-le dans l’espace de travail. Un nouvel essai se fera ensuite automatiquement.
       *[other] Approuvez-le dans l’espace de travail. Ensuite, mettez ce Fonso à la retraite et recrutez-en un nouveau.
    }
hire_workspace_without_folder = L’espace de travail n’a pas encore de dossier.
    .help = { $again ->
        [by_itself] Choisissez-en un pour l’espace de travail. Un nouvel essai se fera ensuite automatiquement.
       *[other] Choisissez-en un pour l’espace de travail. Ensuite, mettez ce Fonso à la retraite et recrutez-en un nouveau.
    }
import_cannot_repeat = Réessayer ne sert à rien pour l’importation de cette discussion.
    .help = Lancez une nouvelle importation pour elle.
import_chat_too_new = Cette discussion vient d’une version de son programme que { -cortexkit } ne peut pas encore lire.
    .help = Mettez { -cortexkit } à jour, puis réessayez.
import_chat_unreadable = Cette discussion n’a pas pu être convertie, donc rien n’a été créé pour elle.
import_copy_changed = Cette discussion a changé après sa vérification, donc son importation s’est arrêtée.
    .help = Lancez une nouvelle importation pour elle.
import_gone = Cette importation n’existe plus.
    .help = Regardez à nouveau vos importations.
import_main_fonso_gone = Le Fonso dont cette discussion devait dépendre a été mis à la retraite.
    .help = Importez à nouveau la discussion.
import_not_enough_space = Il n’y a pas assez de place libre pour convertir cette discussion.
    .help = Libérez de la place, puis réessayez.
import_not_stopped = L’importation de cette discussion ne s’est pas arrêtée, donc il n’y a rien à relancer.
import_old_folder = Cette discussion ne peut pas encore démarrer dans son nouveau dossier, car son programme cherche toujours l’ancien.
    .help = Mettez { -cortexkit } à jour, puis réessayez.
import_persona_missing = { $computer ->
        [here] Le persona de ce Fonso n’est pas installé sur cet ordinateur.
        [unnamed] Le persona de ce Fonso n’est pas installé sur l’ordinateur.
       *[other] Le persona de ce Fonso n’est pas installé sur { $computer }.
    }
    .help = Installez-le, puis réessayez. Le Fonso et la discussion restent tels quels.
import_persona_needs_choices = Le persona de ce Fonso vous demande de choisir des options, donc rien n’a encore été créé pour cette discussion.
    .help = Installez d’abord vous-même le persona, puis réessayez.
import_persona_not_installed = Le persona de ce Fonso n’a pas pu être installé, donc rien n’a encore été créé pour cette discussion.
    .help = Vérifiez la connexion à internet, puis réessayez.
import_persona_refused = Une partie de { -cortexkit } a refusé le persona de ce Fonso, donc rien n’a encore été créé pour cette discussion.
    .help = Réessayez. Si l’importation s’arrête encore, mettez { -cortexkit } à jour.
import_program_missing = { $computer ->
        [here] Le programme d’où vient cette discussion n’est pas installé sur cet ordinateur.
        [unnamed] Le programme d’où vient cette discussion n’est pas installé sur l’ordinateur.
       *[other] Le programme d’où vient cette discussion n’est pas installé sur { $computer }.
    }
    .help = Installez-le, puis réessayez.
import_project_memories_stopped = Les souvenirs et les notes de ce projet n’ont pas pu être repris.
import_publisher_unconfirmed = Le persona de ce Fonso apporte des compétences d’un éditeur que vous n’avez pas confirmé, donc rien n’a encore été créé pour cette discussion.
    .help = Installez d’abord vous-même le persona, pour pouvoir regarder ces compétences. Puis réessayez.
import_running = Une importation est déjà en cours.
    .help = Attendez qu’elle soit terminée, puis réessayez.
import_stopped = L’importation de cette discussion s’est arrêtée.
import_stopped_early = L’importation s’est arrêtée avant qu’un Fonso soit créé pour cette discussion.
    .help = Réessayez.
import_stopped_for_good = L’importation de cette discussion s’est arrêtée après la création de son Fonso et ne peut pas continuer.
    .help = Mettez ce Fonso à la retraite, puis importez à nouveau la discussion.
import_summaries_stopped = L’importation s’est arrêtée pendant la copie des résumés de cette discussion.
    .help = Réessayez. L’importation reprend là où elle s’est arrêtée, avec le même Fonso.
import_undo_history_stopped = L’importation s’est arrêtée pendant la copie de l’historique d’annulation de cette discussion.
    .help = Réessayez. L’importation reprend là où elle s’est arrêtée, avec le même Fonso.
import_waits_for_main_fonso = Cette discussion attend le responsable de son projet, dont l’importation s’est arrêtée.
    .help = Relancez d’abord cette importation-là.
internal_fault = « { -agent-coordination } » a une erreur interne et ne peut pas tout faire en ce moment.
    .help = Redémarrez « { -agent-coordination } ».
item_not_available = { $computer ->
        [here] Rien sur cet ordinateur ne propose cela en ce moment.
        [unnamed] Rien sur l’ordinateur ne propose cela en ce moment.
       *[other] Rien sur { $computer } ne propose cela en ce moment.
    }
meeting_not_started = Cette réunion n’a pas encore commencé.
    .help = Elle commence automatiquement dès qu’assez de membres sont là.
messages_waiting = Des messages importants pour vos Fonsos attendent plus longtemps que d’habitude. Ils sont conservés.
model_not_offered = { $computer ->
        [here] { $model } n’est pas disponible ici.
        [unnamed] { $model } n’est pas disponible sur l’ordinateur.
       *[other] { $model } n’est pas disponible sur { $computer }.
    }
    .help = Choisissez un autre modèle.
needed_by_persona = Le persona de ce Fonso en a besoin, donc cela reste activé.
no_account_usable = Aucun compte ne peut être utilisé pour les modèles de cette tâche.
    .help = Vérifiez vos sessions.
no_model_available = Aucun modèle n’était disponible pour cette tâche.
    .help = Demandez au Fonso de cette tâche de la relancer plus tard.
no_model_fits = Aucun des modèles que vous autorisez ne peut faire cette tâche.
    .help = Autorisez davantage de modèles ou connectez-vous à un autre compte.
no_model_free = Tous les modèles qui pourraient faire cette tâche sont occupés ou ont épuisé leur limite.
    .help = Demandez au Fonso de cette tâche de la relancer plus tard.
no_program_fits = { $computer ->
        [here] Aucun programme sur cet ordinateur ne peut exécuter cette tâche.
        [unnamed] Aucun programme sur l’ordinateur ne peut exécuter cette tâche.
       *[other] Aucun programme sur { $computer } ne peut exécuter cette tâche.
    }
    .help = Vérifiez que « { -model-runner } » est en marche ou installez un autre programme d’agents.
no_program_for_messages = Des messages pour un Fonso n’ont pas pu être remis, car aucun programme n’était là pour les recevoir. Ils sont conservés et partiront dès qu’un programme sera là.
older_messages_need_update = { $fonso ->
        [unnamed] Les anciens messages de ce Fonso ne peuvent pas encore passer dans l’autre programme.
       *[other] Les anciens messages de { $fonso } ne peuvent pas encore passer dans l’autre programme.
    }
    .help = Mettez { -cortexkit } à jour, puis réessayez.
older_messages_not_readable_there = { $fonso ->
        [unnamed] { $program } ne peut pas lire les anciens messages de ce Fonso, donc ils y manqueraient.
       *[other] { $program } ne peut pas lire les anciens messages de { $fonso }, donc ils y manqueraient.
    }
    .help = Choisissez un autre programme.
older_messages_not_ready = { $fonso ->
        [unnamed] Les anciens messages de ce Fonso seraient restés en arrière, donc le passage à l’autre programme n’a pas commencé.
       *[other] Les anciens messages de { $fonso } seraient restés en arrière, donc le passage à l’autre programme n’a pas commencé.
    }
    .help = Réessayez dans un instant.
only_from_your_apps = C’est à vous de faire cela, depuis vos propres applications avec votre session ouverte. Personne d’autre ne le peut.
other_computers_too_old = Vos ordinateurs ne peuvent pas encore tous faire cela.
    .help = Mettez { -cortexkit } à jour sur les autres.
own_store_damaged = La base de données de « { -agent-coordination } » est endommagée, donc elle est seulement lue et rien n’est modifié.
    .help = Laissez { -cortexkit } se vérifier lui-même pour voir ce qui ne va pas.
own_store_in_use = « { -agent-coordination } » attend qu’un autre programme libère sa base de données. Cela prend en général moins d’une minute.
own_store_unreadable = « { -agent-coordination } » n’a pas pu lire sa propre base de données.
    .help = Vérifiez que le disque fonctionne et qu’il reste de la place.
permission_answers_slow = Vos réponses aux questions d’autorisation sont traitées lentement. Aucune n’est perdue.
persona_base_not_possible = Un persona à vous ne peut pas s’appuyer sur celui-ci.
    .help = Choisissez-en un autre comme base.
persona_edited_meanwhile = Ce persona a été modifié depuis que vous l’avez ouvert.
    .help = Ouvrez la version la plus récente, puis faites votre modification.
persona_in_move = { $fonsos ->
        [missing] Des Fonsos avec ce persona sont en cours de déplacement vers un autre ordinateur.
        [one] { $fonsos } est en cours de déplacement vers un autre ordinateur avec ce persona.
       *[other] { $fonsos } sont en cours de déplacement vers un autre ordinateur avec ce persona.
    }
    .help = Réessayez après le déplacement.
persona_in_use = { $fonsos ->
        [missing] Ce persona est encore utilisé.
        [one] { $fonsos } utilise encore ce persona.
       *[other] { $fonsos } utilisent encore ce persona.
    }
    .help = { $fonsos ->
        [missing] Choisissez d’abord un autre persona là où celui-ci est utilisé.
        [one] Donnez d’abord un autre persona à ce Fonso.
       *[other] Donnez-leur d’abord un autre persona.
    }
persona_name_taken = Vous avez déjà un persona de ce nom.
    .help = Choisissez un autre nom.
persona_needed_for_sessions = Les discussions rapides utilisent ce persona et ne pourraient plus démarrer avec cette modification.
    .help = Choisissez d’abord un autre persona pour elles.
persona_not_installed = { $computer ->
        [here] Ce persona n’est pas installé sur cet ordinateur.
        [unnamed] Ce persona n’est pas installé sur l’ordinateur.
       *[other] Ce persona n’est pas installé sur { $computer }.
    }
    .help = Installez-le ou choisissez-en un autre.
persona_not_taken_yet = Le nouveau persona est enregistré, mais la discussion ne l’utilise pas encore.
    .help = Choisissez-le encore une fois pour réessayer.
persona_only_for_fonsos = Ce persona est réservé aux Fonsos et ne convient pas aux discussions rapides.
    .help = Choisissez un autre persona.
persona_option_fixed = Cette option ne peut pas être modifiée dans un persona à vous.
persona_option_taken = Le persona sur lequel celui-ci s’appuie a déjà une option de ce nom.
    .help = Donnez un autre nom à la vôtre.
persona_part_missing = { $computer ->
        [here] Quelque chose dont ce persona a besoin n’est pas disponible sur cet ordinateur.
        [unnamed] Quelque chose dont ce persona a besoin n’est pas disponible sur l’ordinateur.
       *[other] Quelque chose dont ce persona a besoin n’est pas disponible sur { $computer }.
    }
    .help = Choisissez un autre persona ou installez ce qui manque.
persona_text_has_errors = Les instructions du persona contiennent des erreurs.
    .help = Corrigez-les, puis enregistrez à nouveau.
persona_too_many_layers = Ce persona s’appuie sur trop d’autres personas.
    .help = Choisissez comme base un persona plus proche de l’original.
plan_being_reviewed = Ce plan est de nouveau en cours de relecture.
    .help = Répondez quand la nouvelle version sera là.
plugins_unread = Les extensions de ce Fonso n’ont pas pu être vérifiées.
    .help = Réessayez.
program_already_used = { $fonso ->
        [unnamed] Ce Fonso fonctionne déjà avec { $program }.
       *[other] { $fonso } fonctionne déjà avec { $program }.
    }
program_cannot_host = { $program } ne peut pas accueillir la discussion de ce Fonso.
    .help = Choisissez un autre programme.
program_change_gone = Ce changement n’existe plus.
program_change_needs_part = { $module ->
        [missing] Une partie de { -cortexkit } n’est pas en marche, donc le passage à l’autre programme ne peut pas commencer.
       *[other] « { $module } » n’est pas en marche, donc le passage à l’autre programme ne peut pas commencer.
    }
    .help = { $module ->
        [missing] Réessayez quand tout sera en marche.
       *[other] Réessayez quand « { $module } » sera en marche.
    }
program_change_past_stop = Il est trop tard pour arrêter ce changement. Il ira à son terme ou sera annulé automatiquement.
program_change_running = { $fonso ->
        [unnamed] Ce Fonso est déjà en train de changer de programme.
       *[other] { $fonso } est déjà en train de changer de programme.
    }
program_change_unchecked = { $fonso ->
        [unnamed] Impossible de vérifier si la mémoire de ce Fonso peut passer dans l’autre programme.
       *[other] Impossible de vérifier si la mémoire de { $fonso } peut passer dans l’autre programme.
    }
    .help = Réessayez dans un instant.
program_keeps_model = Le programme dans lequel a lieu cette discussion ne peut pas changer le modèle d’une discussion en cours.
    .help = Installez les mises à jour ou commencez une nouvelle discussion avec l’autre modèle.
program_not_ready = { $program } ne peut pas démarrer de discussion en ce moment.
    .help = Réessayez dans un instant ou choisissez un autre programme.
project_folder_not_here = { $folder ->
        [missing] { $computer ->
                [here] Le dossier de ce projet n’est pas sur cet ordinateur.
                [unnamed] Le dossier de ce projet n’est pas sur l’ordinateur.
               *[other] Le dossier de ce projet n’est pas sur { $computer }.
            }
       *[other] { $computer ->
                [here] Le dossier { $folder } de ce projet n’est pas sur cet ordinateur.
                [unnamed] Le dossier { $folder } de ce projet n’est pas sur l’ordinateur.
               *[other] Le dossier { $folder } de ce projet n’est pas sur { $computer }.
            }
    }
    .help = { $computer ->
        [here] Choisissez un dossier qui se trouve sur cet ordinateur ou choisissez un autre ordinateur.
        [unnamed] Choisissez un dossier qui se trouve sur l’ordinateur ou choisissez un autre ordinateur.
       *[other] Choisissez un dossier qui se trouve sur { $computer } ou choisissez un autre ordinateur.
    }
project_gets_fonso = Un Fonso est déjà en cours de préparation pour l’un de ces projets.
    .help = Réessayez quand il sera là.
project_has_fonso = { $fonso ->
        [missing] Ce projet a déjà un responsable.
        [unnamed] Ce projet a déjà un responsable.
       *[other] Ce projet a déjà un responsable : { $fonso }.
    }
    .help = { $fonso ->
        [missing] Recrutez le nouveau Fonso de façon qu’il dépende du responsable du projet.
        [unnamed] Recrutez le nouveau Fonso de façon qu’il dépende du responsable du projet.
       *[other] Recrutez le nouveau Fonso de façon qu’il dépende de { $fonso }.
    }
project_has_unfinished_hire = { $fonso ->
        [unnamed] Un Fonso a été recruté pour ce projet, mais ce recrutement n’est pas terminé.
       *[other] Le Fonso { $fonso } a été recruté pour ce projet, mais ce recrutement n’est pas terminé.
    }
    .help = { $fonso ->
        [unnamed] Mettez ce Fonso à la retraite, puis recrutez-en un nouveau.
       *[other] Mettez { $fonso } à la retraite, puis recrutez un nouveau Fonso.
    }
project_unknown_here = { $computer ->
        [here] Cet ordinateur ne connaît pas ce projet.
        [unnamed] L’ordinateur ne connaît pas ce projet.
       *[other] { $computer } ne connaît pas ce projet.
    }
    .help = Si vous venez de le créer, réessayez dans un instant.
project_without_folder = Ce projet ou cet espace de travail n’a pas encore de dossier.
    .help = Choisissez-lui d’abord un dossier.
project_without_fonso = Ce projet n’a pas encore de responsable dont un nouveau Fonso pourrait dépendre.
    .help = Recrutez d’abord le responsable du projet.
projects_unreadable = Vos projets ne peuvent pas être lus en ce moment, donc rien n’a été lancé.
    .help = Réessayez dans un instant.
purpose_missing = Dites à quoi sert ce Fonso.
purpose_too_long = { $most ->
        [missing] Ce que vous avez écrit sur le rôle de ce Fonso est trop long.
        [one] Ce que vous avez écrit sur le rôle de ce Fonso est trop long. Vous avez droit à { $most } caractère au maximum.
        [many] Ce que vous avez écrit sur le rôle de ce Fonso est trop long. Vous avez droit à { $most } de caractères au maximum.
       *[other] Ce que vous avez écrit sur le rôle de ce Fonso est trop long. Vous avez droit à { $most } caractères au maximum.
    }
question_answered = Cette question a déjà une réponse.
question_changed = Cette question a changé pendant que vous répondiez.
    .help = Regardez-la à nouveau, puis répondez.
question_closed = Cette question est déjà fermée.
question_gone = Cette question n’existe plus.
question_not_saved = Cela n’a pas pu être enregistré.
    .help = Réessayez.
question_not_yours = Ce n’est pas à vous de répondre à cette question.
question_waits_for_fonso = { $fonso ->
        [missing] Cette question est pour un autre Fonso.
        [unnamed] Cette question est pour un autre Fonso.
       *[other] Cette question est pour { $fonso }.
    }
    .help = { $fonso ->
        [missing] Ce Fonso peut répondre ou vous transmettre la question.
        [unnamed] Ce Fonso peut répondre ou vous transmettre la question.
       *[other] { $fonso } peut répondre ou vous transmettre la question.
    }
reason_missing = Dites pourquoi cela ne sera pas corrigé.
records_not_readable_now = « { -agent-coordination } » n’arrive pas à accéder à ses données en ce moment.
    .help = Réessayez dans un instant.
records_skipped = « { -agent-coordination } » a ignoré des messages qu’il n’a pas pu lire.
release_details_wrong = L’une des informations sur cette publication ne peut pas être utilisée.
    .help = Vérifiez les informations, puis réessayez.
release_needs_catalog_base = Ce persona ne peut pas être publié, car il s’appuie sur un persona qui n’est pas dans le Catalogue.
    .help = Choisissez d’abord comme base un persona du Catalogue.
release_not_written = Le dossier de cette publication n’a pas pu être écrit.
    .help = Vérifiez qu’il y a assez de place libre, puis réessayez.
release_running = Cette publication est déjà en préparation.
    .help = Attendez qu’elle soit terminée.
release_version_taken = Cette version est déjà publiée.
    .help = Choisissez un numéro de version plus élevé.
release_without_changes = Rien n’a changé depuis la dernière publication de ce persona.
reports_in_a_circle = Ces Fonsos dépendraient l’un de l’autre.
    .help = Choisissez un autre Fonso dont dépendre.
reports_to_needs_update = Pour qu’un Fonso dépende d’un autre, il faut une version plus récente de { -cortexkit }.
    .help = Mettez { -cortexkit } à jour ou recrutez le Fonso sans le faire dépendre de quelqu’un.
reports_to_not_possible = Aucun Fonso ne peut dépendre de celui que vous avez choisi.
    .help = Choisissez-en un autre du même espace de travail.
request_slow = Une demande à « { -agent-coordination } » prend beaucoup plus de temps que d’habitude.
restore_cut_off = La restauration s’est arrêtée en cours de route, donc vos Fonsos ne sont pas encore revenus.
    .help = { $computer ->
        [here] Annulez la restauration, puis relancez-la. Les données qui étaient auparavant sur cet ordinateur sont toujours là.
        [unnamed] Annulez la restauration, puis relancez-la. Les données qui étaient auparavant sur l’ordinateur sont toujours là.
       *[other] Annulez la restauration, puis relancez-la. Les données qui étaient auparavant sur { $computer } sont toujours là.
    }
review_gone = Cette relecture n’existe plus.
review_note_too_long = Cette note est trop longue.
    .help = Raccourcissez-la ou écrivez-en deux.
room_being_created = Ce salon est encore en cours de création.
    .help = Réessayez dans un instant.
room_being_repaired = Ce salon est déjà en cours de réparation.
    .help = Vous recevrez un avis quand ce sera terminé.
room_busy = Il se passe trop de choses dans ce salon en ce moment.
    .help = Réessayez dans un instant.
room_by_invitation = Vous ne pouvez entrer dans ce salon que sur invitation.
    .help = Demandez à quelqu’un qui est déjà dans le salon de vous inviter.
room_cannot_be_repaired = Ce salon ne peut pas être réparé sans risque.
    .help = Créez-en un nouveau pour continuer.
room_change_unsaved = Il n’est pas certain que cette modification du salon ait été enregistrée.
    .help = Regardez le salon avant de réessayer.
room_closed = Ce salon est fermé.
    .help = Créez-en un nouveau pour continuer.
room_damaged = Ce salon est endommagé.
    .help = Réparez-le, puis réessayez.
room_entered_already = Vous êtes déjà dans ce salon.
room_fonso_already_in = { $fonso ->
        [missing] Ce Fonso est déjà dans ce salon.
        [unnamed] Ce Fonso est déjà dans ce salon.
       *[other] { $fonso } est déjà dans ce salon.
    }
room_fonso_has_no_chat = { $fonso ->
        [missing] Ce Fonso n’a pas de discussion en cours.
        [unnamed] Ce Fonso n’a pas de discussion en cours.
       *[other] { $fonso } n’a pas de discussion en cours.
    }
    .help = Démarrez la discussion, puis invitez à nouveau le Fonso.
room_fonso_not_in = { $fonso ->
        [missing] Ce Fonso n’est plus dans ce salon.
        [unnamed] Ce Fonso n’est plus dans ce salon.
       *[other] { $fonso } n’est plus dans ce salon.
    }
room_fonso_place_unknown = { $fonso ->
        [missing] Ce Fonso n’est pas joignable en ce moment.
        [unnamed] Ce Fonso n’est pas joignable en ce moment.
       *[other] { $fonso } n’est pas joignable en ce moment.
    }
    .help = Réessayez dans une minute.
room_gone = Ce salon n’existe plus.
room_member_stays = { $who ->
        [you] Vous ne pouvez pas vous retirer vous-même d’un salon. Quittez plutôt le salon.
        [person] Seuls des Fonsos peuvent être retirés d’un salon.
       *[other] Le Fonso qui dirige un salon ne peut pas en être retiré.
    }
room_members_only_here = Vous ne pouvez changer les membres que d’une réunion à laquelle vous participez.
    .help = Rejoignez-la d’abord.
room_messages_stuck = Les messages des salons n’arrivent pas à vos Fonsos en ce moment. Ils sont conservés.
room_not_damaged = Ce salon n’est pas endommagé, donc il n’y a rien à réparer.
room_not_member = Vous n’êtes pas dans ce salon.
room_only_on_this_computer = { $computer ->
        [here] { $fonso ->
                [missing] Ce salon n’existe que sur cet ordinateur, et ce Fonso est sur un autre.
                [unnamed] Ce salon n’existe que sur cet ordinateur, et ce Fonso est sur un autre.
               *[other] Ce salon n’existe que sur cet ordinateur, et { $fonso } est sur un autre.
            }
        [unnamed] { $fonso ->
                [missing] Ce salon n’existe que sur un seul ordinateur, et ce Fonso est sur un autre.
                [unnamed] Ce salon n’existe que sur un seul ordinateur, et ce Fonso est sur un autre.
               *[other] Ce salon n’existe que sur un seul ordinateur, et { $fonso } est sur un autre.
            }
       *[other] { $fonso ->
                [missing] Ce salon n’existe que sur { $computer }, et ce Fonso est sur un autre ordinateur.
                [unnamed] Ce salon n’existe que sur { $computer }, et ce Fonso est sur un autre ordinateur.
               *[other] Ce salon n’existe que sur { $computer }, et { $fonso } est sur un autre ordinateur.
            }
    }
    .help = Créez un nouveau salon pour les deux.
room_post_too_long = Ce message est trop long.
    .help = Raccourcissez-le ou joignez le texte sous forme de fichier.
room_posts_too_fast = Trop de messages sont arrivés en peu de temps.
    .help = Réessayez dans un instant.
room_repair_unsaved = La réparation n’a pas pu commencer, et rien n’a changé.
    .help = Réessayez.
room_summary_too_long = Le résumé est trop long.
    .help = Raccourcissez-le, puis fermez à nouveau le salon.
room_title_missing = Le salon a besoin d’un titre.
room_title_too_long = { $most ->
        [one] Le titre d’un salon peut avoir { $most } caractère au maximum.
        [many] Le titre d’un salon peut avoir { $most } de caractères au maximum.
       *[other] Le titre d’un salon peut avoir { $most } caractères au maximum.
    }
rooms_not_connected = Aucun salon ne peut être créé en ce moment, car la connexion entre vos ordinateurs manque.
    .help = Réessayez dans un instant.
service_reconnecting = { -cortexkit } a été mis à jour, et « { -agent-coordination } » s’y reconnecte. Cela peut prendre un moment.
session_cannot_go_on = Cette discussion rapide ne peut pas continuer, car les fichiers de son persona ne sont plus là.
    .help = Commencez-en une nouvelle.
session_deleted_later = Cette discussion sera supprimée dès que le programme dans lequel elle a lieu répondra.
    .help = Vous n’avez pas besoin de la supprimer encore une fois.
session_gone = Cette discussion rapide n’existe plus.
session_starts_with_text = Le premier message d’une discussion rapide doit être du texte.
    .help = Envoyez les fichiers avec le message suivant.
settings_changed_meanwhile = Ces réglages ont changé depuis que vous les avez ouverts.
    .help = Regardez-les à nouveau, puis faites votre modification.
shared_rooms_unreachable = Les salons partagés n’atteignent pas vos autres ordinateurs. Les messages attendent que la connexion revienne.
skill_unreadable = Cette compétence ne peut pas être lue en ce moment.
    .help = Réessayez.
starts_failed = « { -agent-coordination } » n’a pas réussi à démarrer correctement à plusieurs reprises, donc il lit seulement et ne modifie rien.
    .help = Installez une version plus récente ou laissez { -cortexkit } se vérifier lui-même.
switch_check_stalled = La vérification de la mémoire de ce Fonso n’était pas terminée après une heure, donc rien n’a changé.
    .help = Réessayez plus tard.
switch_part_not_understood = « { $module } » a donné une réponse que cette version de { -cortexkit } ne peut pas lire.
    .help = Mettez { -cortexkit } à jour, puis réessayez.
switch_part_refused = « { $module } » a refusé une étape du passage à un autre programme.
switch_part_silent = « { $module } » n’a pas répondu pendant dix minutes, donc le passage à un autre programme s’est arrêté.
    .help = Vérifiez que « { $module } » est en marche, puis réessayez.
switch_saving_stalled = L’enregistrement des anciens messages de ce Fonso n’a pas avancé pendant une heure, donc rien n’a changé.
    .help = Réessayez plus tard.
switch_stopped = Le passage à un autre programme s’est arrêté avant la fin.
    .help = Réessayez plus tard.
switch_summary_stalled = Le résumé de cette discussion n’a pas avancé pendant une heure, donc rien n’a changé.
    .help = Réessayez plus tard.
switch_turn_paused = Ce Fonso est au milieu d’une réponse qui est en pause.
    .help = Arrêtez cette réponse, puis réessayez.
switch_turn_too_long = Ce Fonso répondait encore après 15 minutes, donc rien n’a changé.
    .help = Réessayez quand la réponse sera terminée.
switch_turn_waits_for_limit = Ce Fonso est au milieu d’une réponse qui attend la réinitialisation de la limite de son compte.
    .help = Arrêtez cette réponse, puis réessayez.
switch_turn_waits_for_sign_in = Ce Fonso est au milieu d’une réponse qui attend votre reconnexion.
    .help = Connectez-vous ou arrêtez cette réponse. Puis réessayez.
switch_turn_waits_for_spending = Ce Fonso est au milieu d’une réponse qui attend votre décision sur une limite de dépenses.
    .help = Décidez ou arrêtez cette réponse. Puis réessayez.
task_account_used_up = Le compte utilisé pour cette tâche a épuisé sa limite.
    .help = Elle peut continuer après la réinitialisation de la limite, ou avec un autre modèle.
task_changed_at_start = Cette tâche a été modifiée pendant le choix de son modèle, donc elle n’a pas démarré.
    .help = Demandez à son Fonso de la relancer.
task_cost_changed = Ce que cette tâche peut coûter a changé depuis son approbation, donc elle s’est arrêtée avant l’étape suivante.
    .help = Demandez à son Fonso de la relancer. Le coût sera alors vérifié à nouveau.
task_ended_without_result = Cette tâche s’est terminée par une erreur et n’a rien livré.
task_failed = Cette tâche s’est terminée par une erreur.
task_files_not_copied = Les fichiers pour cette tâche n’ont pas pu être copiés.
task_folder_failed = La copie du projet pour cette tâche n’a pas pu être préparée.
task_folder_unsaved = Le dossier d’une tâche terminée n’a pas pu être enregistré. Il reste où il est.
    .help = Vérifiez qu’il reste de la place sur le disque.
task_never_answered = Cette tâche a démarré, mais n’a jamais répondu.
    .help = Demandez à son Fonso de la relancer.
task_never_started = Cette tâche n’a jamais démarré, car ses instructions ne sont pas arrivées.
    .help = Demandez à son Fonso de la relancer.
task_next_message_lost = Cette tâche n’a pas continué, car ses instructions suivantes ne sont pas arrivées.
    .help = Demandez à son Fonso de la relancer. Elle reprendra avec le travail déjà enregistré.
task_program_unreachable = Le programme qui exécute cette tâche n’était pas joignable.
    .help = Vérifiez qu’il est en marche, puis demandez au Fonso de cette tâche de la relancer.
task_refused_by_program = Le programme qui exécute cette tâche l’a refusée.
task_refused_by_provider = { $company ->
        [missing] Les règles de ce modèle ont arrêté cette tâche.
       *[other] Les règles de { $company } ont arrêté cette tâche.
    }
    .help = Demandez-la avec d’autres mots ou avec un autre modèle.
task_run_failed = Le travail du modèle sur cette tâche s’est terminé par une erreur.
task_stayed_paused = Cette tâche a été mise en pause et n’a pas repris.
    .help = Demandez à son Fonso de la relancer.
task_stopped_from_outside = Ce n’est pas le Fonso qui a arrêté cette tâche, mais autre chose, par exemple un redémarrage.
    .help = Demandez au Fonso de la relancer.
task_went_on_elsewhere = Le compte utilisé pour cette tâche avait épuisé sa limite, donc le travail a continué avec un autre modèle.
time_already_over = Ce moment est déjà passé.
    .help = Choisissez un moment plus tardif.
too_many_chats = { $most ->
        [one] Une importation peut prendre { $most } discussion au maximum.
        [many] Une importation peut prendre { $most } de discussions au maximum.
       *[other] Une importation peut prendre { $most } discussions au maximum.
    }
    .help = Importez-les par plus petits groupes.
too_many_skills_at_hand = { $most ->
        [one] Un Fonso peut avoir { $most } compétence épinglée au maximum.
        [many] Un Fonso peut avoir { $most } de compétences épinglées au maximum.
       *[other] Un Fonso peut avoir { $most } compétences épinglées au maximum.
    }
    .help = Au lieu d’en épingler certaines, laissez le Fonso les chercher.
tools_with_same_name = { $tool ->
        [missing] Deux outils portent le même nom, donc ils ne peuvent pas être activés tous les deux.
       *[other] Deux outils s’appellent { $tool }, donc ils ne peuvent pas être activés tous les deux.
    }
    .help = Désactivez l’un des deux.
turn_failed = La dernière réponse s’est terminée par une erreur.
    .help = Écrivez à nouveau pour continuer.
updates_waiting = Les nouvelles de « { -agent-coordination } » arrivent lentement, donc les applications et vos autres ordinateurs affichent peut-être des informations anciennes pendant un moment.
upload_damaged = Ce fichier n’est pas arrivé en entier.
    .help = Joignez-le à nouveau.
upload_gone = Le fichier n’est plus là.
    .help = Joignez-le à nouveau.
wake_fonsos = { $count ->
        [one] Après la restauration, { $count } Fonso est en sommeil, pour qu’un ancien travail ne reprenne pas tout seul.
        [many] Après la restauration, { $count } de Fonsos sont en sommeil, pour que d’anciens travaux ne reprennent pas tout seuls.
       *[other] Après la restauration, { $count } Fonsos sont en sommeil, pour que d’anciens travaux ne reprennent pas tout seuls.
    }
    .help = { $count ->
        [one] Réveillez-le quand vous voulez qu’il se remette au travail.
       *[other] Réveillez chacun d’eux quand vous voulez qu’il se remette au travail.
    }
wakeups_stuck = Les automatisations ne peuvent pas réveiller vos Fonsos en ce moment. Les réveils sont conservés.
work_records_differ = Ce que « { -agent-coordination } » sait du travail en cours ne correspond pas à ce qui est enregistré.
worker_ended = Cette tâche est déjà terminée.
worker_gone = { $computer ->
        [here] Cette tâche n’est plus sur cet ordinateur.
        [unnamed] Cette tâche n’est plus sur l’ordinateur.
       *[other] Cette tâche n’est plus sur { $computer }.
    }
worker_part_of_plan = Cette tâche est une étape d’un plan plus grand.
    .help = { $fonso ->
        [missing] Son Fonso peut mettre en pause ou arrêter tout le plan.
        [unnamed] Son Fonso peut mettre en pause ou arrêter tout le plan.
       *[other] { $fonso } peut mettre en pause ou arrêter tout le plan.
    }
worker_waits_for_fonso = { $fonso ->
        [missing] Seul son Fonso peut relancer cette tâche.
        [unnamed] Seul son Fonso peut relancer cette tâche.
       *[other] Cette tâche ne peut être relancée que par { $fonso }.
    }
    .help = Demandez-le au Fonso dans sa discussion.
worker_without_pause = Ce type de tâche ne peut pas être mis en pause.
    .help = Laissez-la se terminer ou arrêtez-la.
