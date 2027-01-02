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
automation_conflict = { $automations ->
        [missing] Une automatisation est en pause, car deux de ses versions se contredisent.
        [one] { $automations } est en pause, car deux de ses versions se contredisent.
       *[other] { $automations } sont en pause, car deux versions de chacune se contredisent.
    }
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
bus_unreachable = « { -agent-coordination } » n’arrive pas à joindre « { -message-bus } », donc les applications et vos autres ordinateurs affichent peut-être des informations anciennes.
    .help = Si cela continue, laissez { -cortexkit } se vérifier lui-même.
change_not_confirmed = Vous avez répondu « non » à « Confirmez que c’est vous ».
change_not_made = Une partie de { -cortexkit } n’était pas joignable, donc rien n’a été modifié.
    .help = Réessayez.
change_unknown = On ne sait pas encore si cette modification a été faite.
    .help = Regardez à nouveau dans une minute, avant de réessayer.
chat_already_here = L’une de ces discussions a déjà été importée.
    .help = Laissez-la de côté, puis réessayez.
chat_module_unusable = La fonction « { $module } » est autorisée à consulter vos discussions, mais elle ne peut pas le faire dans celle-ci, donc la discussion n’a pas démarré.
    .help = Mettez « { $module } » à jour ou désactivez cette fonction.
chat_moving = La discussion est en cours de transfert vers un autre ordinateur ou un autre programme.
    .help = Réessayez quand ce sera terminé.
chat_program_not_running = { $program ->
        [missing] Le programme de discussion ne répond pas.
       *[other] { $program } ne répond pas.
    }
    .help = Vérifiez qu’il est en marche, puis réessayez.
chat_program_too_old = { $program ->
        [missing] Le programme de discussion doit être mis à jour pour utiliser le nouveau dossier.
       *[other] { $program } doit être mis à jour pour utiliser le nouveau dossier.
    }
    .help = Installez les mises à jour, puis réessayez.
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
        [missing] Ce dossier n’existe pas.
       *[other] Il n’y a pas de dossier à cet emplacement : { $folder }.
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
fonso_admission_wait = { $reason ->
        [computer_replaced] Un autre ordinateur a pris le relais. Les réponses aux messages viennent maintenant de cet ordinateur.
        [residence_pending] Après une copie ou une restauration, { -cortexkit } doit encore vérifier où ce Fonso travaille.
        [replacement_summary_pending] L’ordinateur d’origine est de nouveau utilisé. { -cortexkit } vérifie quel travail a été interrompu.
        [folder_not_approved] Le dossier du projet doit encore être approuvé après la restauration.
        [restored_chat_pending] { -cortexkit } vérifie la discussion restaurée avec le programme qui l’exécute.
        [restored_chat_missing] Ce Fonso ne peut pas répondre, car sa discussion est absente après la restauration.
       *[other] Ce Fonso ne peut pas encore recevoir de messages.
    }
    .help = { $reason ->
        [computer_replaced] Continuez sur l’ordinateur qui a pris le relais.
        [residence_pending] Vérifiez que l’ordinateur est en ligne. Si la vérification ne se termine pas, recherchez les mises à jour.
        [replacement_summary_pending] Les messages attendent la fin de la vérification.
        [folder_not_approved] Approuvez le dossier du projet ou choisissez son emplacement actuel.
        [restored_chat_pending] Les messages attendent la fin de la vérification.
        [restored_chat_missing] Restaurez une sauvegarde qui contient la discussion, ou recrutez un nouveau Fonso pour ce travail.
       *[other] Consultez l’état de ce Fonso sur son ordinateur.
    }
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
    .help = Modifiez ses réglages là-bas.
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
    .help = { $by ->
        [missing] Demandez que le recrutement vous soit proposé à nouveau, pour voir ce qui est nouveau.
        [unnamed] Demandez que le recrutement vous soit proposé à nouveau, pour voir ce qui est nouveau.
       *[other] Demandez à { $by } de vous proposer à nouveau le recrutement, pour voir ce qui est nouveau.
    }
hire_install_expired = Ce recrutement a attendu trop longtemps, donc personne n’a été recruté.
    .help = { $by ->
        [missing] Demandez qu’il vous soit proposé à nouveau.
        [unnamed] Demandez qu’il vous soit proposé à nouveau.
       *[other] Demandez à { $by } de vous le proposer à nouveau.
    }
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
    .help = { $by ->
        [missing] Demandez que le recrutement vous soit proposé à nouveau, pour voir la nouvelle version.
        [unnamed] Demandez que le recrutement vous soit proposé à nouveau, pour voir la nouvelle version.
       *[other] Demandez à { $by } de vous proposer à nouveau le recrutement, pour voir la nouvelle version.
    }
hire_persona_not_allowed = Un Fonso ne peut pas être recruté avec ce persona.
    .help = Choisissez un persona de { -cortexkit }.
hire_persona_not_ready = Le persona de ce Fonso n’est pas encore prêt.
    .help = { $again ->
        [by_itself] Un nouvel essai se fera automatiquement.
       *[other] Mettez ce Fonso à la retraite, puis recrutez-en un nouveau.
    }
hire_place_not_possible = Un Fonso de ce type ne peut pas être recruté ici.
    .help = Choisissez un autre projet ou un autre espace de travail.
hire_program_busy = { $program ->
        [missing] Le programme dans lequel a lieu la discussion de ce Fonso est occupé.
       *[other] { $program }, le programme dans lequel a lieu la discussion de ce Fonso, est occupé.
    }
    .help = { $again ->
        [by_itself] Un nouvel essai se fera automatiquement.
       *[other] Mettez ce Fonso à la retraite, puis recrutez-en un nouveau.
    }
hire_program_too_old = { $program ->
        [missing] Le programme dans lequel a lieu la discussion de ce Fonso ne peut pas démarrer de nouvelles discussions.
       *[other] { $program }, le programme dans lequel a lieu la discussion de ce Fonso, ne peut pas démarrer de nouvelles discussions.
    }
    .help = { $again ->
        [by_itself] Installez les mises à jour. Un nouvel essai se fera ensuite automatiquement.
       *[other] Installez les mises à jour. Ensuite, mettez ce Fonso à la retraite et recrutez-en un nouveau.
    }
hire_program_unreachable = { $program ->
        [missing] Le programme dans lequel a lieu la discussion de ce Fonso ne répond pas.
       *[other] { $program }, le programme dans lequel a lieu la discussion de ce Fonso, ne répond pas.
    }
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
import_model_not_usable = { $model ->
        [missing] Le programme de cette discussion ne peut pas utiliser le modèle de la discussion ici.
       *[other] Le programme de cette discussion ne peut pas utiliser { $model } ici.
    }
    .help = Choisissez un autre modèle ou réessayez.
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
import_program_missing = { $program ->
        [missing] { $computer ->
            [here] Le programme d’où vient cette discussion n’est pas installé sur cet ordinateur.
            [unnamed] Le programme d’où vient cette discussion n’est pas installé sur l’ordinateur.
           *[other] Le programme d’où vient cette discussion n’est pas installé sur { $computer }.
        }
       *[other] { $computer ->
            [here] Cette discussion vient de { $program }, qui n’est pas installé sur cet ordinateur.
            [unnamed] Cette discussion vient de { $program }, qui n’est pas installé sur l’ordinateur.
           *[other] Cette discussion vient de { $program }, qui n’est pas installé sur { $computer }.
        }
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
move_part_missing = { $problem ->
        [switched_off] « { $module } » est désactivé sur l’ordinateur vers lequel le Fonso devait être déplacé, et le Fonso en a besoin.
        [too_old] « { $module } » est trop ancien sur l’ordinateur vers lequel le Fonso devait être déplacé, et le Fonso en a besoin.
        [not_running] « { $module } » ne fonctionne pas sur l’ordinateur vers lequel le Fonso devait être déplacé, et le Fonso en a besoin.
        [not_installed] « { $module } » n’est pas installé sur l’ordinateur vers lequel le Fonso devait être déplacé, et le Fonso en a besoin.
       *[other] « { $module } » ne peut pas être utilisé sur l’ordinateur vers lequel le Fonso devait être déplacé, et le Fonso en a besoin.
    }
    .help = { $problem ->
        [switched_off] Activez-le là-bas, puis déplacez à nouveau le Fonso.
        [too_old] Mettez-le à jour là-bas, puis déplacez à nouveau le Fonso.
        [not_running] Démarrez-le là-bas, puis déplacez à nouveau le Fonso.
        [not_installed] Installez-le là-bas, puis déplacez à nouveau le Fonso.
       *[other] Vérifiez-le là-bas, puis déplacez à nouveau le Fonso.
    }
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
older_messages_cannot_move_now = { $fonso ->
        [unnamed] La discussion de ce Fonso ne peut pas passer dans un autre programme pour le moment.
       *[other] La discussion de { $fonso } ne peut pas passer dans un autre programme pour le moment.
    }
    .help = Réessayez plus tard.
older_messages_damaged = { $fonso ->
        [unnamed] Certains anciens messages de ce Fonso manquent ou sont endommagés. Sa discussion ne peut donc pas passer dans un autre programme. Le Fonso continue à travailler dans son programme actuel.
       *[other] Certains anciens messages de { $fonso } manquent ou sont endommagés. La discussion ne peut donc pas passer dans un autre programme. { $fonso } continue à travailler dans son programme actuel.
    }
older_messages_need_summary = { $fonso ->
        [unnamed] Certains anciens messages de ce Fonso ne pourront passer dans l’autre programme qu’une fois l’historique de la discussion résumé à nouveau.
       *[other] Certains anciens messages de { $fonso } ne pourront passer dans l’autre programme qu’une fois l’historique de la discussion résumé à nouveau.
    }
    .help = Le résumé est généré automatiquement. Réessayez plus tard.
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
program_change_past_stop = Il est trop tard pour arrêter ce changement. Soit il ira à son terme, soit le Fonso reviendra de lui-même à son ancien programme.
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
project_folder_changing = Le dossier de ce projet est en cours de déplacement, donc rien de nouveau n’y démarre en ce moment.
    .help = Réessayez dans un instant.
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
release_has_local_skills = Ce persona ne peut pas être publié, car il utilise des dossiers de compétences qui se trouvent uniquement sur cet ordinateur.
    .help = Publiez d’abord ces compétences ou retirez-les du persona.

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
fonso_not_made_here = { $fonsos ->
        [missing] { $computer ->
                [here] Un Fonso qui vit maintenant sur cet ordinateur perdrait des données plus récentes avec cette sauvegarde, donc rien n’a été modifié.
                [unnamed] Un Fonso qui vit maintenant sur l’ordinateur concerné perdrait des données plus récentes avec cette sauvegarde, donc rien n’a été modifié.
               *[other] Un Fonso qui vit maintenant sur { $computer } perdrait des données plus récentes avec cette sauvegarde, donc rien n’a été modifié.
            }
        [one] { $computer ->
                [here] { $fonsos } vit maintenant sur cet ordinateur et perdrait des données plus récentes avec cette sauvegarde, donc rien n’a été modifié.
                [unnamed] { $fonsos } vit maintenant sur l’ordinateur concerné et perdrait des données plus récentes avec cette sauvegarde, donc rien n’a été modifié.
               *[other] { $fonsos } vit maintenant sur { $computer } et perdrait des données plus récentes avec cette sauvegarde, donc rien n’a été modifié.
            }
       *[other] { $computer ->
                [here] { $fonsos } vivent maintenant sur cet ordinateur et perdraient des données plus récentes avec cette sauvegarde, donc rien n’a été modifié.
                [unnamed] { $fonsos } vivent maintenant sur l’ordinateur concerné et perdraient des données plus récentes avec cette sauvegarde, donc rien n’a été modifié.
               *[other] { $fonsos } vivent maintenant sur { $computer } et perdraient des données plus récentes avec cette sauvegarde, donc rien n’a été modifié.
            }
    }
    .help = { $fonsos ->
        [missing] Restaurez la sauvegarde sur un autre ordinateur, ou déplacez d’abord ce Fonso vers un autre ordinateur.
        [one] Restaurez la sauvegarde sur un autre ordinateur, ou déplacez d’abord ce Fonso vers un autre ordinateur.
       *[other] Restaurez la sauvegarde sur un autre ordinateur, ou déplacez d’abord ces Fonsos vers un autre ordinateur.
    }
review_gone = Cette relecture n’existe plus.
review_note_too_long = Cette note est trop longue.
    .help = Raccourcissez-la ou écrivez-en deux.
room_being_created = Ce salon est encore en cours de création.
    .help = Réessayez dans un instant.
room_being_repaired = Ce salon est déjà en cours de réparation.
    .help = Vous recevrez un avis quand ce sera terminé.
room_busy = Ce salon a trop de modifications à traiter en ce moment.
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
spending_not_checked = { -cortexkit } ne peut pas vérifier vos limites de dépenses pour le moment, donc rien n’a été lancé.
    .help = Réessayez dans quelques minutes.
spending_unsettled = « { -spending-tracker } » additionne encore ce que vous avez dépensé jusqu’ici, donc rien n’a été lancé.
    .help = Réessayez dans une minute.
starts_failed = « { -agent-coordination } » n’a pas réussi à démarrer correctement à plusieurs reprises, donc il lit seulement et ne modifie rien.
    .help = Installez une version plus récente ou laissez { -cortexkit } se vérifier lui-même.
switch_check_stalled = La vérification de la mémoire de ce Fonso n’était pas terminée après une heure, donc rien n’a changé.
    .help = Réessayez plus tard.
switch_not_enough_space = { $needed ->
        [missing] { $computer ->
            [here] Cet ordinateur n’a pas assez d’espace libre sur le disque pour le changement. Rien n’a été déplacé.
            [unnamed] L’ordinateur n’a pas assez d’espace libre sur le disque pour le changement. Rien n’a été déplacé.
           *[other] { $computer } n’a pas assez d’espace libre sur le disque pour le changement. Rien n’a été déplacé.
        }
       *[other] { $free ->
            [missing] { $computer ->
                [here] Cet ordinateur n’a pas assez d’espace libre sur le disque pour le changement. Rien n’a été déplacé.
                [unnamed] L’ordinateur n’a pas assez d’espace libre sur le disque pour le changement. Rien n’a été déplacé.
               *[other] { $computer } n’a pas assez d’espace libre sur le disque pour le changement. Rien n’a été déplacé.
            }
           *[other] { $computer ->
                [here] Le changement nécessite { $needed } d’espace libre sur le disque, et cet ordinateur en a { $free }. Rien n’a été déplacé.
                [unnamed] Le changement nécessite { $needed } d’espace libre sur le disque, et l’ordinateur en a { $free }. Rien n’a été déplacé.
               *[other] Le changement nécessite { $needed } d’espace libre sur le disque, et { $computer } en a { $free }. Rien n’a été déplacé.
            }
        }
    }
    .help = Libérez de l’espace, puis réessayez.
switch_part_not_understood = « { $module } » a donné une réponse que cette version de { -cortexkit } ne peut pas lire.
    .help = Mettez { -cortexkit } à jour, puis réessayez.
switch_part_refused = « { $module } » a refusé une étape du passage à un autre programme.
switch_part_silent = « { $module } » n’a pas répondu pendant dix minutes, donc le passage à un autre programme s’est arrêté.
    .help = Vérifiez que « { $module } » est en marche, puis réessayez.
switch_saving_stalled = L’enregistrement des anciens messages de ce Fonso n’a pas avancé pendant une heure, donc rien n’a changé.
    .help = Réessayez plus tard.
switch_stopped = Le passage à un autre programme s’est arrêté avant la fin.
    .help = Réessayez plus tard.
switch_summary_spend_limit = { $resets ->
        [missing] Il fallait d’abord résumer la discussion du Fonso, mais une limite de dépenses a été atteinte. Rien n’a été déplacé.
       *[other] Il fallait d’abord résumer la discussion du Fonso, mais une limite de dépenses a été atteinte. Rien n’a été déplacé. La réinitialisation aura lieu à ce moment : { $resets }.
    }
    .help = Augmentez la limite ou attendez sa réinitialisation avant de relancer le changement.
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
task_cost_declined = Vous n’avez pas autorisé la dépense liée à l’étape suivante. La tâche s’est donc arrêtée.
task_goes_on_without_extra_cost = Une limite de dépenses a été atteinte. La tâche continue avec un modèle sans frais supplémentaires. Vous n’avez rien à faire.
task_waits_for_model = { $waits_for ->
    [missing] La tâche attend un modèle.
    [paid_choice] La tâche attend votre décision concernant une clé facturée à l’utilisation.
    [concurrency_full] La tâche attend, car le modèle exécute déjà le nombre maximal de tâches simultanées autorisé par le compte.
    [routing_outage] La tâche attend, car « { -ai-model-routing } » ne répond pas.
   *[other] La tâche attend un modèle.
}

work_waits_for_paid_choice = Le travail est en attente de votre décision concernant une clé facturée à l’utilisation.
work_waits_for_paid_choice_more = Le seul modèle qui pourrait faire ce travail nécessite une clé dont chaque utilisation vous est facturée. Dans « Sessions et clés », indiquez si les Fonsos peuvent l’utiliser. Sans votre accord, le travail reste en attente.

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
task_program_too_old = Le programme qui exécute cette tâche ne peut pas faire ce qu’il faut pour elle.
    .help = Mettez { -cortexkit } à jour, puis demandez au Fonso de cette tâche de la relancer.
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
turn_running = Une réponse est en cours.
    .help = Réessayez quand la réponse sera terminée.
updates_waiting = « { -agent-coordination } » tarde à transmettre les nouvelles informations. Les applications et vos autres ordinateurs affichent donc peut-être encore d’anciennes informations.
upload_damaged = Ce fichier n’est pas arrivé en entier.
    .help = Joignez-le à nouveau.
upload_gone = Le fichier n’est plus là.
    .help = Joignez-le à nouveau.
wake_fonsos = { $count ->
        [0] Après la restauration, des Fonsos sont en sommeil, pour que d’anciens travaux ne reprennent pas tout seuls.
        [1] Après la restauration, un Fonso est en sommeil, pour qu’un ancien travail ne reprenne pas tout seul.
        [many] Après la restauration, { $count } de Fonsos sont en sommeil, pour que d’anciens travaux ne reprennent pas tout seuls.
       *[other] Après la restauration, { $count } Fonsos sont en sommeil, pour que d’anciens travaux ne reprennent pas tout seuls.
    }
    .help = { $count ->
        [1] Réveillez-le quand vous voulez qu’il se remette au travail.
       *[other] Réveillez chacun d’eux quand vous voulez qu’il se remette au travail.
    }
wakeups_stuck = Les automatisations ne peuvent pas réveiller vos Fonsos en ce moment. Les réveils sont conservés.
work_records_differ = Ce que « { -agent-coordination } » sait du travail en cours ne correspond pas à ce qui est enregistré.
work_running = { $count ->
        [0] Des tâches sont encore en cours dans ce dossier.
        [1] Une tâche est encore en cours dans ce dossier.
        [many] { $count } de tâches sont encore en cours dans ce dossier.
       *[other] { $count } tâches sont encore en cours dans ce dossier.
    }
    .help = Réessayez quand le travail sera terminé.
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
allow = Autoriser
allow_module = Autoriser « { $module } » dans vos discussions sur { $on } ?
allow_module_more = Autoriser « { $module } » à faire plus dans vos discussions sur { $on } ?
change_given_up = { $fonso } reste sur { $from }
change_not_possible = Le changement de programme ({ $from } → { $to }) a été abandonné. { $why ->
        [unknown_chat] « { -context-and-memory-manager } » ne connaît pas la discussion du Fonso, donc sa mémoire ne peut pas suivre.
        [memory_moving] La mémoire du Fonso est déjà en cours de transfert.
        [memory_moved] La mémoire du Fonso a déjà été transférée ailleurs.
        [busy] La discussion du Fonso était occupée par un autre travail. Réessayez plus tard.
        [needs_an_answer] Le Fonso doit répondre une fois dans sa discussion avant que sa mémoire puisse suivre. Envoyez-lui un message, puis réessayez.
        [memory_behind] Les messages les plus récents du Fonso ne sont pas encore dans sa mémoire. Réessayez dans quelques minutes.
        [summaries_off] Les résumés sont désactivés pour la discussion du Fonso, donc sa mémoire ne peut pas suivre.
        [other_change_open] Un autre changement est déjà ouvert pour la discussion du Fonso.
        [no_cut] Pour l’instant, l’historique du Fonso ne peut pas être divisé sans risque. Réessayez après sa prochaine réponse.
        [no_history] La discussion du Fonso n’a pas encore d’historique, donc il n’y a rien à transférer.
        [memory_not_ready] La mémoire du Fonso n’était pas prête au bout de 15 minutes. Réessayez plus tard.
        [memory_refused] « { -context-and-memory-manager } » a trouvé dans la mémoire du Fonso quelque chose qui ne peut pas encore suivre.
        [older_messages_differ] La liste des anciens messages du Fonso ne correspond pas à celle de son dernier changement. Réessayer ne servira à rien avant une mise à jour.
        [older_messages_not_saved] { $from } ne peut pas encore enregistrer les anciens messages du Fonso pour { $to }.
        [older_messages_not_read] { $to } ne peut pas encore lire les anciens messages du Fonso. Mettez { -cortexkit } à jour, puis réessayez.
        [not_enough_space] { $computer ->
            [here] Cet ordinateur n’a pas assez d’espace libre sur le disque. Libérez de l’espace, puis réessayez.
            [unnamed] L’un de vos ordinateurs n’a pas assez d’espace libre sur le disque. Libérez de l’espace, puis réessayez.
           *[other] { $computer } n’a pas assez d’espace libre sur le disque. Libérez de l’espace, puis réessayez.
        }
        [memory_left_behind] { $to } n’a pas reçu la mémoire du Fonso. Réessayez. Si cela s’arrête encore à cet endroit, { $from } a besoin d’une mise à jour.
        [spending_limit] Il fallait d’abord résumer la discussion du Fonso, mais une limite de dépenses a été atteinte. Augmentez la limite ou réessayez après sa réinitialisation.
       *[other] Rien n’a été transféré. La page du Fonso en dit plus.
    }
change_part_failed = { $how ->
        [refused] « { $module } » a refusé une étape du passage à { $to }, donc rien n’a été transféré.
        [silent] « { $module } » n’a pas répondu pendant dix minutes, donc le passage à { $to } a été abandonné et rien n’a été transféré.
       *[not_understood] « { $module } » a donné une réponse que cette version de { -cortexkit } ne peut pas lire, donc le passage à { $to } a été abandonné et rien n’a été transféré.
    }
change_stalled = { $step ->
        [summary] Le résumé de l’historique n’a pas avancé pendant une heure, donc le passage à { $to } a été abandonné.
        [check] La vérification de la mémoire n’était pas terminée au bout d’une heure, donc le passage à { $to } a été abandonné.
       *[saving] L’enregistrement des anciens messages n’a pas avancé pendant une heure, donc le passage à { $to } a été abandonné.
    } Réessayez plus tard.
change_stuck = Le passage de { $fonso } à { $to } s’est arrêté à mi-chemin
change_stuck_more = Les messages attendent la fin du changement. Ouvrez la page de { $fonso } pour voir pourquoi il s’est arrêté, et réessayez depuis cette page.
change_turn_paused = { $why ->
        [limit] Une réponse inachevée attend que la limite du compte associé au modèle se renouvelle, et un changement ne peut commencer qu’après une réponse. Arrêtez cette réponse, puis réessayez.
        [spending] Une réponse inachevée attend votre décision sur une limite de dépenses, et un changement ne peut commencer qu’après une réponse. Décidez ou arrêtez cette réponse, puis réessayez.
        [sign_in] Une réponse inachevée attend que vous vous reconnectiez au compte associé au modèle, et un changement ne peut commencer qu’après une réponse. Reconnectez-vous à ce compte ou arrêtez cette réponse, puis réessayez.
       *[other] Une réponse est en pause, et un changement ne peut commencer qu’après une réponse. Arrêtez cette réponse, puis réessayez.
    }
change_turn_too_long = Une réponse était encore en cours après 15 minutes, donc le passage à { $to } a été abandonné. Réessayez quand la réponse sera terminée.
change_waits = { $to } n’est pas encore prêt pour { $fonso }
change_waits_more = La discussion est enregistrée, et le changement continuera tout seul quand { $to } répondra. Vous n’avez rien à faire.
chat_module_gone = { $how ->
        [removed] { $computer ->
            [here] La fonction « { $module } » a été retirée de cet ordinateur
            [unnamed] La fonction « { $module } » a été retirée d’un ordinateur
           *[other] La fonction « { $module } » a été retirée de { $computer }
        }
       *[stopped] { $computer ->
            [here] La fonction « { $module } » a été désactivée sur cet ordinateur
            [unnamed] La fonction « { $module } » a été désactivée sur un ordinateur
           *[other] La fonction « { $module } » a été désactivée sur { $computer }
        }
    }
chat_module_gone_more = Vos discussions continuent sans ce module. Ce qu’il aurait vérifié ou modifié est maintenant transmis tel quel au modèle.
chat_module_gone_needed = { $how ->
        [removed] { $computer ->
            [here] La fonction « { $module } » a été retirée de cet ordinateur
            [unnamed] La fonction « { $module } » a été retirée d’un ordinateur
           *[other] La fonction « { $module } » a été retirée de { $computer }
        }
       *[stopped] { $computer ->
            [here] La fonction « { $module } » a été désactivée sur cet ordinateur
            [unnamed] La fonction « { $module } » a été désactivée sur un ordinateur
           *[other] La fonction « { $module } » a été désactivée sur { $computer }
        }
    }
chat_module_gone_needed_more = { $fonsos ->
        [missing] Un Fonso a besoin de ce module et ne peut pas utiliser les outils que le module vérifie tant qu’il n’est pas de retour.
        [one] { $fonsos } a besoin de ce module et ne peut pas utiliser les outils que le module vérifie tant qu’il n’est pas de retour.
       *[other] { $fonsos } ont besoin de ce module et ne peuvent pas utiliser les outils que le module vérifie tant qu’il n’est pas de retour.
    } Vos autres discussions continuent sans lui.
do_not_allow = Ne pas autoriser
fonso_admission_wait_notice = { $computer ->
        [here] { $fonsos } { $fonsos ->
                [one] ne peut
               *[other] ne peuvent
            } pas recevoir de messages sur cet ordinateur pour le moment
        [unnamed] { $fonsos } { $fonsos ->
                [one] ne peut
               *[other] ne peuvent
            } pas recevoir de messages sur l’un de vos ordinateurs pour le moment
       *[other] { $fonsos } { $fonsos ->
                [one] ne peut
               *[other] ne peuvent
            } pas recevoir de messages sur { $computer } pour le moment
    }
fonso_admission_wait_notice_more = { $reason ->
        [computer_replaced] L’ordinateur a été remplacé par un autre. C’est maintenant sur cet autre ordinateur que les messages reçoivent une réponse.
        [residence_pending] Les données de l’ordinateur ont été copiées ou restaurées, et { -cortexkit } doit encore confirmer quels Fonsos y travaillent. Les messages attendent cette confirmation. Vérifiez que l’ordinateur est en ligne. Si la situation ne change pas, recherchez les mises à jour.
        [replacement_summary_pending] L’ordinateur est de nouveau utilisé après avoir été remplacé par un autre, et { -cortexkit } vérifie encore quel travail a été interrompu. Les messages attendent la fin de cette vérification.
        [folder_not_approved] Les données proviennent d’une sauvegarde, et le dossier du projet n’est pas encore approuvé sur l’ordinateur. Approuvez le dossier ou choisissez son emplacement actuel. D’ici là, les messages attendent.
        [restored_chat_pending] Les messages attendent pendant que { -cortexkit } vérifie la discussion restaurée avec le programme qui l’exécute.
       *[restored_chat_missing] La discussion n’est pas sur l’ordinateur, et sans elle, personne ne peut répondre. Restaurez une sauvegarde qui contient la discussion, ou recrutez un nouveau Fonso pour ce travail.
    }
fonso_chat_missing = La discussion de { $fonso } n’est pas dans la sauvegarde.
fonso_chat_missing_more = Le tableau, les tâches et les messages sont là, mais aucune réponse n’est possible sans la discussion. Restaurez une autre sauvegarde qui la contient, ou recrutez un nouveau Fonso pour ce travail.
fonso_chat_takes_no_changes = { $fonso } ne reçoit plus de nouvelles instructions ni de nouveaux outils
fonso_chat_takes_no_changes_more = CortexKit a modifié un réglage qui reste fixe une fois la discussion lancée. { $fonso } continue de travailler comme avant. Pour appliquer la modification, déplacez ce Fonso vers un autre programme : une nouvelle discussion y démarrera et l’historique sera conservé.
fonso_chat_not_started = La discussion de { $fonso } n’a pas démarré
fonso_chat_not_started_more = Les messages en attente sont conservés. Le prochain essai aura lieu d’ici une heure, ou tout de suite si vous changez le modèle ou le dossier du projet.
fonso_chat_refuses_messages = La discussion de { $fonso } refuse les messages
fonso_chat_refuses_messages_more = { $waiting ->
        [1] Le message en attente est conservé. Il sera renvoyé quand le programme de la discussion redémarrera, ou quand vous changerez les réglages de { $fonso }.
       *[other] Les { $waiting } messages en attente sont tous conservés. Ils seront renvoyés quand le programme de la discussion redémarrera, ou quand vous changerez les réglages de { $fonso }.
    }
fonso_files_kept = { $computer ->
        [here] Les fichiers propres à { $fonso } sont encore sur cet ordinateur
        [unnamed] Les fichiers propres à { $fonso } sont encore sur un ordinateur
       *[other] Les fichiers propres à { $fonso } sont encore sur { $computer }
    }
fonso_files_kept_more = { $fonso } a pris sa retraite, mais ses fichiers n’ont pas été supprimés. Ils sont dans { $folder }. Copiez ce que vous voulez garder. Vous pourrez ensuite supprimer le dossier.
fonso_files_stayed = { $computer ->
        [here] Les fichiers propres à { $fonso } sont restés sur cet ordinateur
        [unnamed] Les fichiers propres à { $fonso } sont restés sur l’ancien ordinateur
       *[other] Les fichiers propres à { $fonso } sont restés sur { $computer }
    }
fonso_files_stayed_more = Ils sont dans { $folder }. Copiez ceux qui sont nécessaires sur le nouvel ordinateur, et demandez là-bas à { $fonso } dans quel dossier se fait son travail.
fonso_files_left_more = Tous les fichiers sont encore dans { $folder }. { $count ->
        [1] Fichier omis : { $files }
       *[other] { $count } fichiers omis : { $files }
    }
fonso_files_not_archived = { $how ->
        [all] Les fichiers propres à { $fonso } ne figurent pas dans l’archive
       *[some] Certains fichiers propres à { $fonso } ne figurent pas dans l’archive
    }
fonso_files_not_archived_more = Les fichiers sont encore dans { $folder }. L’archivage ne les supprime pas.
fonso_files_not_written = { $computer ->
        [here] Impossible d’enregistrer certains fichiers propres à { $fonso } sur cet ordinateur
        [unnamed] Impossible d’enregistrer certains fichiers propres à { $fonso } sur le nouvel ordinateur
       *[other] Impossible d’enregistrer certains fichiers propres à { $fonso } sur { $computer }
    }
fonso_files_not_written_more = Tous les fichiers sont encore sur l’ordinateur d’origine de { $fonso }. { $count ->
        [1] Fichier omis : { $files }
       *[other] { $count } fichiers omis : { $files }
    }
fonso_files_stayed_some = { $computer ->
        [here] Certains fichiers propres à { $fonso } sont restés sur cet ordinateur
        [unnamed] Certains fichiers propres à { $fonso } sont restés sur l’ancien ordinateur
       *[other] Certains fichiers propres à { $fonso } sont restés sur { $computer }
    }
fonso_folder_not_approved = { $fonso } attend que vous approuviez son dossier
fonso_folder_not_approved_more = { $waiting ->
        [1] Le message en attente est conservé.
       *[other] Les { $waiting } messages en attente sont tous conservés.
    } Dès que vous aurez approuvé le dossier dans son projet, tout partira.
fonso_gets_no_messages = { $fonso } ne reçoit pas les messages
fonso_gets_no_messages_more = Le programme de la discussion les refuse sans cesse. { $waiting ->
        [1] Le message en attente est conservé et sera réessayé.
       *[other] Les { $waiting } messages en attente sont tous conservés et seront réessayés.
    }
fonso_messages_on_hold = Les messages pour { $fonso } sont retenus
fonso_messages_on_hold_more = Le programme de la discussion les a refusés, et réessayer ne sert à rien. { $waiting ->
        [1] Le message en attente est conservé.
       *[other] Les { $waiting } messages en attente sont tous conservés.
    } Tout partira quand la discussion sera configurée à nouveau, par exemple quand { $fonso } changera de programme.
fonso_needs_sign_in = { $fonso } a besoin que vous vous connectiez
fonso_needs_sign_in_more = { $computer ->
        [here] Son modèle est fourni par { $company }, et personne n’est connecté à { $company } sur cet ordinateur.
        [unnamed] Son modèle est fourni par { $company }, et personne n’est connecté à { $company } sur l’ordinateur.
       *[other] Son modèle est fourni par { $company }, et personne n’est connecté à { $company } sur { $computer }.
    } Connectez-vous ou choisissez un autre modèle. D’ici là, les messages attendent.
fonso_needs_spending_check = { $fonso } attend une nouvelle vérification du coût
fonso_needs_spending_check_more = L’approbation précédente ne correspond plus à ce travail, donc rien n’a été envoyé. Écrivez à { $fonso } pour continuer. Le coût sera alors vérifié à nouveau.
fonso_runs_again = { $fonso } fonctionne à nouveau, et les messages en attente partent
fonso_turns_fail = { $count ->
        [1] { $fonso } ne peut pas répondre : la dernière réponse s’est terminée par une erreur
       *[other] { $fonso } ne peut pas répondre : les { $count } dernières réponses se sont terminées par une erreur
    }
fonso_turns_fail_more = Début : { $since }. Les messages attendent qu’une réponse aboutisse à nouveau.
fonso_waits_for_answer = { $fonso } attend votre réponse depuis { $waited }
fonso_waits_for_module = { $fonso } attend « { $module } », que vous n’avez pas autorisé dans ses discussions
fonso_waits_for_module_more = Autorisez-le à cet endroit, ou donnez un autre persona à { $fonso }.
fonso_without_account = { $fonso } ne peut pas fonctionner, car aucun compte n’est libre pour son modèle
fonso_without_account_more = Les messages sont conservés et partiront dès qu’un compte sera libre, ou quand vous choisirez un autre modèle.
fonsos_reported_elsewhere = { $computer ->
        [here] Plusieurs Fonsos de cet ordinateur ont été signalés en même temps sur un autre
        [unnamed] Plusieurs Fonsos d’un ordinateur ont été signalés en même temps sur un autre
       *[other] Plusieurs Fonsos de { $computer } ont été signalés en même temps sur un autre ordinateur
    }
fonsos_reported_elsewhere_more = Ce n’est pas un déplacement normal, donc aucune de leurs discussions n’a été arrêtée. Regardez sur la page de chacun où il fonctionne. Si l’un d’eux a vraiment été déplacé, redémarrez « { -agent-coordination } » une fois le déplacement terminé.
fonsos_without_chat = { $fonsos ->
        [one] { $fonsos } ne peut pas répondre, car ce Fonso est arrivé après ce moment. Mettez ce Fonso à la retraite, puis recrutez-le à nouveau.
       *[other] { $fonsos } ne peuvent pas répondre, car ces Fonsos sont arrivés après ce moment. Mettez-les à la retraite, puis recrutez-les à nouveau.
    }
hire_again_approve = Recruter { $name } même si ce que le persona installe a changé ?
hire_changed = Ce que le persona installe a changé après votre première approbation, donc le recrutement en attend une nouvelle.
hire_fonso = Recruter un nouveau Fonso nommé { $name } ?
hire_lives_on = Le nouveau Fonso travaillera sur { $on }, l’ordinateur du Fonso qui le propose.
hire_model = Modèle : { $model }.
hire_persona = Persona : { $persona }.
hire_program = Programme : { $program }.
hire_purpose = Objectif :
hire_starts_in = Il démarre dans le dossier { $folder }.
hire_tag = Étiquette : { $tag }.
hire_workspace_head = Recruter un nouveau responsable de l’espace de travail nommé { $name } ?
hook_answer_add = Peut lire les réponses du modèle et y ajouter du texte.
hook_answer_read = Peut lire les réponses du modèle.
hook_call_ask = Peut vous poser une question avant l’exécution d’un appel d’outil.
hook_call_change = Peut modifier un appel d’outil avant son exécution.
hook_call_stop = Peut arrêter un appel d’outil avant son exécution.
hook_message_add = Peut lire vos messages et y ajouter du texte.
hook_message_change = Peut lire vos messages et les modifier avant que le modèle les voie.
hook_message_read = Peut lire vos messages.
hook_new = Nouveau :
hook_only_count = { $count ->
        [one] Seulement pour { $count } outil.
       *[other] Seulement pour { $count } outils.
    }
hook_only_tools = Seulement pour { $tools }.
hook_result_add = Peut lire les résultats des outils et y ajouter du texte.
hook_result_change = Peut lire les résultats des outils et les modifier avant que le modèle ou un programme les voie.
hook_result_read = Peut lire les résultats des outils.
hook_tools = { $what ->
        [call_stop] Appels d’outil que le module peut arrêter
        [call_ask] Appels d’outil sur lesquels le module peut vous poser une question
        [call_change] Appels d’outil que le module peut modifier
        [result_change] Outils dont le module peut lire et modifier les résultats
        [result_add] Outils dont le module peut lire les résultats et y ajouter du texte
       *[result_read] Outils dont le module peut lire les résultats
    }
hook_until_removed = Cette autorisation vaut pour tous vos Fonsos sur { $on } et pour le travail qu’ils confient, jusqu’à ce que vous la révoquiez sur la page « Autorisations ».
hook_waits_calls = Si le module n’est pas en marche, ces appels d’outil ne sont pas exécutés.
hook_waits_messages = Si le module n’est pas en marche, vos messages ne peuvent pas être envoyés.
hook_waits_results = Si le module n’est pas en marche, le modèle ne reçoit pas les résultats de ces outils.
import_brought_nothing = { $chats ->
        [0] Impossible de reprendre les souvenirs et les notes de vos projets
        [1] La discussion n’a pas pu être reprise
       *[other] Aucune des { $chats } discussions n’a été reprise
    }
import_brought_nothing_more = { $again ->
        [yes] Regardez dans l’importation ce qui l’a arrêtée, puis réessayez.
       *[no] Regardez dans l’importation ce qui l’a arrêtée.
    }
import_finished = { $computer ->
        [here] { $chats ->
            [0] Maintenant ici : souvenirs et notes de vos projets
            [1] La discussion est maintenant ici
           *[other] Les { $chats } discussions sont toutes ici
        }
        [unnamed] { $chats ->
            [0] Repris : souvenirs et notes de vos projets
            [1] La discussion a été reprise
           *[other] Les { $chats } discussions ont toutes été reprises
        }
       *[other] { $chats ->
            [0] Maintenant sur { $computer } : souvenirs et notes de vos projets
            [1] La discussion est maintenant sur { $computer }
           *[other] Les { $chats } discussions sont toutes sur { $computer }
        }
    }
import_finished_in_part = Discussions reprises : { $ready } sur { $chats }
import_finished_in_part_more = { $again ->
        [yes] Regardez dans l’importation ce qui a arrêté les autres, puis réessayez-les.
       *[no] Regardez dans l’importation ce qui a arrêté les autres.
    }
import_finished_more = Tous les Fonsos de ces projets peuvent utiliser ces souvenirs et ces notes.
import_long_chats = Une longue discussion peut mettre quelques minutes à afficher tous ses messages.
import_projects_failed = { $projects ->
        [1] Les souvenirs et les notes d’un projet n’ont pas pu être repris.
       *[other] Les souvenirs et les notes de { $projects } projets n’ont pas pu être repris.
    }
import_projects_in_part = Souvenirs et notes repris, par projet : { $ready } sur { $projects }
import_projects_missing = { $computer ->
        [here] { $chats ->
            [1] La discussion est maintenant ici, mais tout n’a pas suivi
           *[other] Les { $chats } discussions sont toutes ici, mais tout n’a pas suivi
        }
        [unnamed] { $chats ->
            [1] La discussion a été reprise, mais tout n’a pas suivi
           *[other] Les { $chats } discussions ont toutes été reprises, mais tout n’a pas suivi
        }
       *[other] { $chats ->
            [1] La discussion est maintenant sur { $computer }, mais tout n’a pas suivi
           *[other] Les { $chats } discussions sont toutes sur { $computer }, mais tout n’a pas suivi
        }
    }
import_see_why = { $again ->
        [yes] La raison est indiquée dans l’importation. Vous pouvez réessayer depuis cette page.
       *[no] La raison est indiquée dans l’importation.
    }
install_persona = Persona { $name } { $version } :
install_persona_needed = Persona { $name } { $version }, sur lequel un autre repose :
install_role = Rôle pour agents auxiliaires { $name } { $version } :
install_skill = Compétence { $name } { $version } :
message_delivered_late = Votre message à { $fonso } est finalement arrivé
message_delivered_late_more = { $computer ->
        [here] { $to ->
            [missing] L’autre ordinateur l’a accepté à temps, mais cet ordinateur vient seulement de l’apprendre.
            [unnamed] L’autre ordinateur l’a accepté à temps, mais cet ordinateur vient seulement de l’apprendre.
           *[other] { $to } l’a accepté à temps, mais cet ordinateur vient seulement de l’apprendre.
        }
        [unnamed] { $to ->
            [missing] L’autre ordinateur l’a accepté à temps, mais l’ordinateur qui l’a transmis vient seulement de l’apprendre.
            [unnamed] L’autre ordinateur l’a accepté à temps, mais l’ordinateur qui l’a transmis vient seulement de l’apprendre.
           *[other] { $to } l’a accepté à temps, mais l’ordinateur qui l’a transmis vient seulement de l’apprendre.
        }
       *[other] { $to ->
            [missing] L’autre ordinateur l’a accepté à temps, mais { $computer } vient seulement de l’apprendre.
            [unnamed] L’autre ordinateur l’a accepté à temps, mais { $computer } vient seulement de l’apprendre.
           *[other] { $to } l’a accepté à temps, mais { $computer } vient seulement de l’apprendre.
        }
    } Ne le renvoyez pas.
message_not_delivered = Votre message n’est pas arrivé à { $fonso }
message_not_delivered_file = { $to ->
        [missing] { $fonso } vit sur un autre ordinateur, et un message avec un fichier ne peut pas encore y être transmis.
        [unnamed] { $fonso } vit sur un autre ordinateur, et un message avec un fichier ne peut pas encore y être transmis.
       *[other] { $fonso } vit sur { $to }, et un message avec un fichier ne peut pas encore y être transmis.
    } Envoyez-le plutôt dans la discussion de { $fonso } dans Alfonso.
message_not_delivered_long = { $to ->
        [missing] { $fonso } vit sur un autre ordinateur, et votre message est trop long pour y être transmis.
        [unnamed] { $fonso } vit sur un autre ordinateur, et votre message est trop long pour y être transmis.
       *[other] { $fonso } vit sur { $to }, et votre message est trop long pour y être transmis.
    } Divisez-le, ou envoyez-le dans la discussion de { $fonso } dans Alfonso.
message_not_delivered_offline = { $to ->
        [missing] { $fonso } vit sur un autre ordinateur, et cet autre ordinateur est injoignable depuis { $waited }.
        [unnamed] { $fonso } vit sur un autre ordinateur, et cet autre ordinateur est injoignable depuis { $waited }.
       *[other] { $fonso } vit sur { $to }, et cet autre ordinateur est injoignable depuis { $waited }.
    } Renvoyez votre message quand { $to ->
        [missing] cet autre ordinateur
        [unnamed] cet autre ordinateur
       *[other] { $to }
    } sera allumé.
module = Module
module_as_before_until_answer = Tant que vous n’avez pas répondu, « { $module } » fait seulement ce que vous avez autorisé avant.
module_unused_until_answer = Tant que vous n’avez pas répondu, « { $module } » n’est utilisé dans aucune discussion.
move_unconfirmed = { $to ->
        [missing] Le déplacement de { $fonso } vers un autre ordinateur n’est pas terminé
        [unnamed] Le déplacement de { $fonso } vers un autre ordinateur n’est pas terminé
       *[other] Le déplacement de { $fonso } vers { $to } n’est pas terminé
    }
move_unconfirmed_more = Le Fonso y travaille déjà, mais cet autre ordinateur n’a pas encore confirmé qu’il a toutes les données. { $computer ->
        [here] La copie qui est ici reste telle quelle.
        [unnamed] La copie de l’ancien ordinateur reste telle quelle.
       *[other] La copie de { $computer } reste telle quelle.
    }
program = Programme
program_takes_no_messages = Les messages n’arrivent pas à « { $module } »
program_takes_no_messages_more = { $fonsos ->
        [one] { $fonsos } n’en a pas reçu depuis { $stuck }.
       *[other] { $fonsos } n’en ont pas reçu depuis { $stuck }.
    } Les messages attendent et arriveront quand tout fonctionnera à nouveau.
project_folder_gone = Certaines discussions ont perdu le dossier de leur projet
project_folder_gone_more = Le dossier { $folder } a été retiré de son projet, et aucun autre dossier ne l’a remplacé. Les Fonsos et les discussions rapides qui y travaillaient attendent. Pour que tout puisse continuer, ajoutez à nouveau ce dossier au projet.
records_set_back = Les données enregistrées de { -cortexkit } datent d’un moment antérieur
records_set_back_more = Il manque ce qui s’est passé entre ces deux moments : { $from } et { $to }. Des messages peuvent être perdus ou arriver deux fois, un travail terminé peut sembler encore ouvert, et les questions auxquelles vous avez répondu sont à nouveau ouvertes.
retire_fonso = Mettre à la retraite le Fonso recruté { $fonso } ?
retire_means = La mise à la retraite est définitive. La discussion du Fonso est supprimée, son travail s’arrête et ses questions sont fermées. Enregistrez donc d’abord ce dont vous avez encore besoin dans la discussion.
room_copy_removed = { $computer ->
        [here] Le salon « { $room } » n’est plus sur cet ordinateur : sa copie n’a pas pu être reconstruite
        [unnamed] Le salon « { $room } » n’est plus sur un ordinateur : sa copie n’a pas pu être reconstruite
       *[other] Le salon « { $room } » n’est plus sur { $computer } : sa copie n’a pas pu être reconstruite
    }
room_flows_again = Les messages circulent à nouveau.
room_gets_nothing = { $computer ->
        [here] Salon « { $room } » : plus aucun message n’arrive de vos autres ordinateurs
        [unnamed] Salon « { $room } » : sur un ordinateur, plus aucun message n’arrive des autres
       *[other] Salon « { $room } » : sur { $computer }, plus aucun message n’arrive de vos autres ordinateurs
    }
room_holds_posts = Le salon « { $room } » retient des messages
room_holds_posts_more = Depuis dix minutes, on ne sait pas sur quel ordinateur sont certains membres. Les messages partiront dès que ce sera connu.
room_only_here = { $computer ->
        [here] Le salon « { $room } » n’existe plus que sur cet ordinateur, avec tout son historique
        [unnamed] Le salon « { $room } » n’existe plus que sur un seul ordinateur, avec tout son historique
       *[other] Le salon « { $room } » n’existe plus que sur { $computer }, avec tout son historique
    }
room_only_here_more = Les nouveaux messages du salon n’arrivent plus sur vos autres ordinateurs.
room_partly_rebuilt = { $computer ->
        [here] Le salon « { $room } » n’est reconstruit qu’en partie sur cet ordinateur
        [unnamed] Le salon « { $room } » n’est reconstruit qu’en partie sur un ordinateur
       *[other] Le salon « { $room } » n’est reconstruit qu’en partie sur { $computer }
    }
room_partly_rebuilt_more = { $before ->
        [missing] Messages récupérés : { $back }.
       *[other] Messages récupérés : { $back } sur { $before }.
    } { $computer ->
        [here] Les autres ne sont plus lisibles sur cet ordinateur.
        [unnamed] Les autres ne sont plus lisibles sur l’ordinateur.
       *[other] Les autres ne sont plus lisibles sur { $computer }.
    }
room_paused_damaged = Le salon « { $room } » est en pause
room_paused_damaged_more = Un message venu d’un autre ordinateur est endommagé, et les suivants attendent.
room_posts_carried = { $computer ->
        [here] Les messages que seul cet ordinateur avait sont maintenant sur vos autres ordinateurs.
        [unnamed] Les messages que seul l’ordinateur concerné avait sont maintenant sur vos autres ordinateurs.
       *[other] Les messages que seul { $computer } avait sont maintenant sur vos autres ordinateurs.
    }
room_rebuilt = { $computer ->
        [here] Le salon « { $room } » est reconstruit sur cet ordinateur
        [unnamed] Le salon « { $room } » est reconstruit sur un ordinateur
       *[other] Le salon « { $room } » est reconstruit sur { $computer }
    }
room_rebuilt_more = Tous les messages que vos ordinateurs partagent y sont.
room_still_damaged = { $computer ->
        [here] Le salon « { $room } » est toujours endommagé sur cet ordinateur
        [unnamed] Le salon « { $room } » est toujours endommagé sur un ordinateur
       *[other] Le salon « { $room } » est toujours endommagé sur { $computer }
    }
room_still_damaged_more = { $computer ->
        [here] Ici, les messages n’ont pas changé.
        [unnamed] Là-bas, les messages n’ont pas changé.
       *[other] Les messages de { $computer } n’ont pas changé.
    }
room_why = { $why ->
        [incomplete] Les autres ordinateurs n’ont plus tous les messages nécessaires pour le reconstruire.
        [gap] Il manque une partie de l’historique partagé, ou deux ordinateurs ont des versions différentes du même salon.
        [unreadable] Un message de l’historique partagé n’a pas pu être ouvert ou enregistré.
       *[not_received] L’historique partagé est arrivé incomplet ou illisible.
    }
rooms_not_allowed = { $computer ->
        [here] Cet ordinateur n’a pas l’autorisation d’accéder aux salons partagés
        [unnamed] L’un de vos ordinateurs n’a pas l’autorisation d’accéder aux salons partagés
       *[other] { $computer } n’a pas l’autorisation d’accéder aux salons partagés
    }
rooms_not_allowed_more = Ses salons partagés ne reçoivent aucun message des autres ordinateurs.
rooms_paused_identity = { $computer ->
        [here] Les salons partagés sont en pause sur cet ordinateur
        [unnamed] Les salons partagés sont en pause sur un ordinateur
       *[other] Les salons partagés sont en pause sur { $computer }
    }
rooms_paused_identity_more = { $computer ->
        [here] Les salons connaissent cet ordinateur sous une autre identité.
        [unnamed] Les salons connaissent l’ordinateur sous une autre identité.
       *[other] Les salons connaissent { $computer } sous une autre identité.
    }
rooms_stuck = { $computer ->
        [here] Les messages des salons partagés ne quittent pas cet ordinateur
        [unnamed] Les messages des salons partagés ne quittent pas l’un de vos ordinateurs
       *[other] Les messages des salons partagés ne quittent pas { $computer }
    }
rooms_stuck_more = Le prochain message à envoyer a été écrit par un autre ordinateur.
runs_scripts = Peut exécuter ces scripts : { $scripts }
spend_limit_too_little_left = { $period ->
        [day] Limite de dépenses peut-être insuffisante pour la prochaine étape : { $limit } par jour
        [month] Limite de dépenses peut-être insuffisante pour la prochaine étape : { $limit } par mois
       *[other] Limite de dépenses peut-être insuffisante pour la prochaine étape : { $limit } par période
    }
spend_limit_too_little_left_more = { $covers ->
        [everything] La limite compte tout le travail payant.
        [fonso] { $name ->
            [missing] La limite compte ce que dépense l’un de vos Fonsos.
           *[other] La limite compte ce que dépense le Fonso { $name }.
        }
        [project] { $name ->
            [missing] La limite compte ce que dépense l’un de vos projets.
           *[other] La limite compte ce que dépense le projet { $name }.
        }
        [sign_in] { $name ->
            [missing] La limite compte ce qui est dépensé avec l’un de vos comptes connectés.
           *[other] La limite compte ce qui est dépensé avec le compte connecté { $name }.
        }
       *[other] La limite compte une partie de votre travail payant.
    } Restant : { $left }. Utilisé ou réservé pour le travail en cours : { $used }. Le travail continuera tout seul quand un autre travail sera terminé, quand vous augmenterez la limite ou quand elle sera réinitialisée. Réinitialisation : { $resets }.
spend_limit_used_up = { $period ->
        [day] Limite de dépenses épuisée : { $limit } par jour
        [month] Limite de dépenses épuisée : { $limit } par mois
       *[other] Limite de dépenses épuisée : { $limit } par période
    }
spend_limit_used_up_more = { $covers ->
        [everything] La limite compte tout le travail payant.
        [fonso] { $name ->
            [missing] La limite compte ce que dépense l’un de vos Fonsos.
           *[other] La limite compte ce que dépense le Fonso { $name }.
        }
        [project] { $name ->
            [missing] La limite compte ce que dépense l’un de vos projets.
           *[other] La limite compte ce que dépense le projet { $name }.
        }
        [sign_in] { $name ->
            [missing] La limite compte ce qui est dépensé avec l’un de vos comptes connectés.
           *[other] La limite compte ce qui est dépensé avec le compte connecté { $name }.
        }
       *[other] La limite compte une partie de votre travail payant.
    } Utilisé ou réservé pour le travail en cours : { $used }. Le travail payant est refusé jusqu’à la réinitialisation de la limite, ou jusqu’à ce que vous l’augmentiez. Réinitialisation : { $resets }.
turn_too_long = La dernière demande dépassait la limite du modèle. { $requested ->
        [0] Le nombre de tokens de la demande n’est pas connu.
       *[other] Nombre approximatif de tokens dans la demande : { $requested }.
    } { $window ->
        [0] La limite exacte du modèle n’est pas connue.
       *[other] Nombre maximal accepté par le modèle : { $window }.
    }
turn_too_long_unknown = La dernière demande était plus longue que ce que le modèle accepte.
work_stuck = { $kind ->
        [worker] Un agent auxiliaire de { $fonso } n’avance plus
        [research] Une recherche de { $fonso } n’avance plus
        [review] Une relecture par plusieurs modèles pour { $fonso } n’avance plus
       *[other] Un travail de { $fonso } n’avance plus
    }
work_stuck_more = Rien n’a avancé pendant { $stuck }, et { $fonso } ne l’a pas réglé après deux alertes. Parlez-en à { $fonso }.
work_waits_for_any_room = Du travail attend qu’un modèle se libère
work_waits_for_any_room_more = { $count ->
        [1] Une tâche attend.
       *[other] { $count } tâches attendent.
    } Début de l’attente : { $since }. Tous les modèles que ce travail peut utiliser sont occupés ou ont épuisé leur limite. Prochain essai : { $next }. Le travail continuera tout seul.
work_waits_for_room = Du travail attend, car { $model } n’est pas libre
work_waits_for_room_more = { $count ->
        [1] Une tâche attend.
       *[other] { $count } tâches attendent.
    } Début de l’attente : { $since }. Prochain essai : { $next }. Le travail continuera tout seul.
worker_folder_not_joined = Le dossier d’un agent auxiliaire de programmation n’est pas relié au projet déplacé
worker_folder_not_joined_more = Tous les fichiers sont encore dans { $folder }. Un nouvel essai se fait automatiquement chaque minute. Pour réparer cela vous-même, ouvrez le nouveau dossier du projet dans un terminal et exécutez : git worktree repair
hook_removed_both = Désormais, les appels d’outil de vos Fonsos sont exécutés sans la vérification de ce module, et vos Fonsos voient vos messages et les résultats des outils sans ses modifications.
hook_removed_changes = Désormais, vos Fonsos voient vos messages et les résultats des outils sans les modifications de ce module.
hook_removed_checks = Désormais, les appels d’outil de vos Fonsos sont exécutés sans la vérification de ce module.
module_answer_faulty = Le module « { $module } » est en marche, mais sa description de ce qu’il fait dans les discussions est incorrecte. Une autre version du module peut y remédier.
module_chats_go_on = Vos discussions continuent sans ce module.
module_chats_wait = Les nouvelles discussions attendent que cela change, ou que vous désactiviez le module ou révoquiez son autorisation sur la page « Autorisations ». Celles qui sont déjà en cours continuent telles quelles.
module_denied = « { $module } » n’est pas autorisé à intervenir dans vos discussions.
module_denied_more = « { $module } » n’est pas autorisé à faire plus dans vos discussions que ce que vous avez autorisé avant.
module_needs_newer = { $programs ->
        [broca] Le module « { $module } » a besoin de quelque chose que « { -model-runner } » ne sait pas faire. Une version plus récente de « { -model-runner } » ou du module peut y remédier.
        [thalamus] Le module « { $module } » a besoin de quelque chose que « { -third-party-harnesses } » ne sait pas faire. Une version plus récente de « { -third-party-harnesses } » ou du module peut y remédier.
       *[both] Le module « { $module } » a besoin de quelque chose que « { -model-runner } » et « { -third-party-harnesses } » ne savent pas faire. Des versions plus récentes des deux ou du module peuvent y remédier.
    }
module_not_answering = Le module « { $module } » est en marche, mais il n’a pas répondu la dernière fois qu’une discussion lui a demandé ce qu’il fait.
module_not_supported = { $programs ->
        [broca] « { -model-runner } » ne sait pas utiliser des modules comme « { $module } ». Une mise à jour de « { -model-runner } » peut y remédier.
        [thalamus] « { -third-party-harnesses } » ne sait pas utiliser des modules comme « { $module } ». Une mise à jour de « { -third-party-harnesses } » peut y remédier.
       *[both] « { -model-runner } » et « { -third-party-harnesses } » ne savent pas utiliser des modules comme « { $module } ». Une mise à jour des deux peut y remédier.
    }
module_program_too_old = { $programs ->
        [broca] Ce que le module « { $module } » fait dans les discussions nécessite une version plus récente de « { -model-runner } ».
        [thalamus] Ce que le module « { $module } » fait dans les discussions nécessite une version plus récente de « { -third-party-harnesses } ».
       *[both] Ce que le module « { $module } » fait dans les discussions nécessite des versions plus récentes de « { -model-runner } » et « { -third-party-harnesses } ».
    }
module_refused_to_say = Le module « { $module } » est en marche, mais il a refusé de dire ce qu’il fait dans les discussions.
your_chats = Vos discussions

fonso_persona_missing = { $computer ->
        [here] Le persona de { $fonso } n’est plus installé sur cet ordinateur.
        [unnamed] Le persona de { $fonso } n’est plus installé sur son ordinateur.
       *[other] Le persona de { $fonso } n’est plus installé sur { $computer }.
    }
fonso_persona_missing_more = { $fonso } continue de travailler avec les instructions et les outils dont il dispose. Pour apporter des modifications, réinstallez le persona depuis le Catalogue ou choisissez-en un autre sur la page de { $fonso }.
fonso_newest_chat = { $state ->
        [goes_on] { $fonso } continue dans sa discussion la plus récente.
        [not_yet] { $fonso } ne peut pas encore continuer dans sa discussion la plus récente.
        [not_found] La discussion la plus récente de { $fonso } n’a pas encore été retrouvée.
        [not_known] { $fonso } ne peut pas encore continuer.
       *[newer_gone] { $fonso } reste dans sa discussion actuelle.
    }
fonso_newest_chat_more = { $state ->
        [goes_on] En revenant à un état antérieur, { -cortexkit } ne connaissait plus qu’une ancienne discussion de { $fonso }. { -cortexkit } a retrouvé la plus récente et { $fonso } y travaille de nouveau.
        [not_yet] { -cortexkit } est revenu à un état antérieur. { $fonso } doit reprendre sa discussion la plus récente, mais le programme qui la gère ne le permet pas encore. Les messages destinés à { $fonso } restent en attente et { -cortexkit } continue d’essayer.
        [not_found] Depuis son retour à un état antérieur, { -cortexkit } ne connaît plus qu’une ancienne discussion de { $fonso }, déjà terminée. Les messages destinés à { $fonso } restent en attente et { -cortexkit } relance la recherche toutes les heures. Si { $fonso } a travaillé sur un autre de vos ordinateurs, allumez-le.
        [not_known] Après son retour à un état antérieur, { -cortexkit } doit d’abord déterminer quelle discussion de { $fonso } est la plus récente. Le programme qui détient cette information n’a pas encore répondu. Les messages destinés à { $fonso } restent en attente et { -cortexkit } continue de l’interroger.
       *[newer_gone] Vous avez choisi la discussion plus récente, mais elle n’est plus là. { $fonso } continue dans sa discussion actuelle.
    }
