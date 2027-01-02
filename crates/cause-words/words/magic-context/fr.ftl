memories_unreadable = Les souvenirs ne peuvent pas être lus en ce moment.
    .help = Réessayez dans un instant. Si cela continue, laissez { -cortexkit } se vérifier lui-même.
chats_unreadable = Les informations sur cette discussion ne peuvent pas être lues en ce moment.
    .help = Réessayez dans un instant. Si cela continue, laissez { -cortexkit } se vérifier lui-même.
search_unreadable = La recherche dans les messages de cette discussion n’est pas possible en ce moment.
    .help = Réessayez dans un instant. Si cela continue, laissez { -cortexkit } se vérifier lui-même.
messages_lost = La recherche ne couvre pas certains anciens messages de cette discussion, car leur copie enregistrée est illisible.
chat_ready_with_next_message = Cela s’affichera après le prochain message dans la discussion.
    .help = Envoyez un message dans la discussion pour voir cela.
chat_not_started = Cela s’affichera après la prochaine réponse dans la discussion.
    .help = Envoyez un message dans la discussion pour voir cela.
project_without_chats = { $project ->
        [missing] Dans ce projet, aucune discussion n’a encore utilisé « { -context-and-memory-manager } ».
        [unnamed] Dans ce projet, aucune discussion n’a encore utilisé « { -context-and-memory-manager } ».
       *[other] Dans { $project }, aucune discussion n’a encore utilisé « { -context-and-memory-manager } ».
    }
memory_gone = Ce souvenir n’est plus disponible.
summary_gone = Ce résumé n’est plus disponible.
chat_unknown = « { -context-and-memory-manager } » ne connaît pas cette discussion.
    .help = La discussion elle-même n’est pas touchée.
chat_not_unique = Deux discussions ont le même identifiant, donc aucune des deux ne peut être affichée. L’erreur vient de nous, et vous n’y pouvez rien.
    .help = Vos discussions fonctionnent comme avant.
head_changed_meanwhile = Le contexte de cette discussion a changé entre-temps.
    .help = Rouvrez-le pour voir son état actuel.
answer_too_large = C’est trop volumineux pour être affiché.
chat_being_deleted = Cette discussion est en cours de suppression.
function_unknown = Cette version de « { -context-and-memory-manager } » ne sait pas encore faire cela.
    .help = Mettez « { -context-and-memory-manager } » à jour.
store_unreadable = { $computer ->
        [here] « { -context-and-memory-manager } » n’a pas pu lire ses données dans la sauvegarde, donc tout reste ici comme avant.
        [unnamed] « { -context-and-memory-manager } » n’a pas pu lire ses données dans la sauvegarde, donc tout reste comme avant sur cet ordinateur.
       *[other] « { -context-and-memory-manager } » n’a pas pu lire ses données dans la sauvegarde, donc tout reste comme avant sur { $computer }.
    }
    .help = Essayez avec une autre sauvegarde.
kept_not_written = { $computer ->
        [here] « { -context-and-memory-manager } » n’a pas pu ajouter à la sauvegarde ce que vous avez fait sur cet ordinateur, donc tout reste ici comme avant.
        [unnamed] « { -context-and-memory-manager } » n’a pas pu ajouter à la sauvegarde ce que vous avez fait sur l’ordinateur concerné, donc tout y reste comme avant.
       *[other] « { -context-and-memory-manager } » n’a pas pu ajouter à la sauvegarde ce que vous avez fait sur { $computer }, donc tout y reste comme avant.
    }
    .help = Réessayez. Si cela continue, laissez { -cortexkit } se vérifier lui-même.
fonso_not_made_here = { $computer ->
        [here] Un Fonso qui vit maintenant sur cet ordinateur perdrait des données plus récentes avec cette sauvegarde, donc rien n’a été modifié.
        [unnamed] Un Fonso qui vit maintenant sur l’ordinateur concerné perdrait des données plus récentes avec cette sauvegarde, donc rien n’a été modifié.
       *[other] Un Fonso qui vit maintenant sur { $computer } perdrait des données plus récentes avec cette sauvegarde, donc rien n’a été modifié.
    }
    .help = Restaurez la sauvegarde sur un autre ordinateur, ou déplacez d’abord ce Fonso vers un autre ordinateur.
summary_without_model = Aucun modèle d’IA ne peut résumer cette discussion en ce moment.
summary_approval_changed = Le prix ou le compte utilisé pour résumer cette discussion a changé après la vérification de votre limite de dépenses.
    .help = La limite est vérifiée à nouveau pour le prochain résumé.
summary_totals_missing = Les résumés de cette discussion sont en attente, car les dépenses sur vos autres ordinateurs n’ont pas pu être vérifiées.
    .help = Une nouvelle tentative a lieu régulièrement, à quelques minutes d’intervalle.
database_damaged = { $computer ->
        [here] Une base de données de « { -context-and-memory-manager } » est endommagée, donc les discussions sur cet ordinateur ne peuvent pas continuer.
        [unnamed] Une base de données de « { -context-and-memory-manager } » est endommagée, donc les discussions sur l’ordinateur concerné ne peuvent pas continuer.
       *[other] Une base de données de « { -context-and-memory-manager } » est endommagée, donc les discussions sur { $computer } ne peuvent pas continuer.
    }
    .help = Choisissez une sauvegarde. Si vous n’en avez pas, envoyez un rapport de diagnostic. Ne supprimez pas le fichier, car son contenu est peut-être encore récupérable.
database_missing = { $computer ->
        [here] La base de données contenant vos souvenirs, notes et résumés (mc.db) n’a pas été trouvée. Les discussions ne peuvent donc pas continuer sur cet ordinateur.
        [unnamed] La base de données contenant vos souvenirs, notes et résumés (mc.db) n’a pas été trouvée. Les discussions ne peuvent donc pas continuer sur l’ordinateur concerné.
       *[other] La base de données contenant vos souvenirs, notes et résumés (mc.db) n’a pas été trouvée. Les discussions ne peuvent donc pas continuer sur { $computer }.
    }
    .help = Si vous avez déplacé le fichier, remettez-le à sa place. Sinon, choisissez une sauvegarde. Si vous n’en avez pas, envoyez un rapport de diagnostic.
