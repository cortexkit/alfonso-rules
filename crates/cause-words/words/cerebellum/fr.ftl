removal_refused = { $computer ->
        [here] Une autorisation que vous avez révoquée s’applique toujours sur cet ordinateur, car la révocation n’a pas pu être enregistrée.
        [unnamed] Une autorisation que vous avez révoquée s’applique toujours sur l’ordinateur, car la révocation n’a pas pu être enregistrée.
       *[other] Une autorisation que vous avez révoquée s’applique toujours sur { $computer }, car la révocation n’a pas pu être enregistrée.
    }
    .help = { $computer ->
        [here] Désactivez « { -browser-and-computer-use } » pour l’instant, afin que rien ne puisse utiliser l’autorisation. Demandez ensuite de l’aide sur cortexkit.io/support.
        [unnamed] Désactivez « { -browser-and-computer-use } » sur l’ordinateur pour l’instant, afin que rien ne puisse utiliser l’autorisation. Demandez ensuite de l’aide sur cortexkit.io/support.
       *[other] Désactivez « { -browser-and-computer-use } » sur { $computer } pour l’instant, afin que rien ne puisse utiliser l’autorisation. Demandez ensuite de l’aide sur cortexkit.io/support.
    }
shared_change_not_saved = { $computer ->
        [here] Une modification des autorisations partagées entre vos ordinateurs n’a pas pu être enregistrée, donc les anciennes s’appliquent encore sur cet ordinateur.
        [unnamed] Une modification des autorisations partagées entre vos ordinateurs n’a pas pu être enregistrée, donc les anciennes s’appliquent encore sur l’ordinateur concerné.
       *[other] Une modification des autorisations partagées entre vos ordinateurs n’a pas pu être enregistrée, donc les anciennes s’appliquent encore sur { $computer }.
    }
    .help = { $computer ->
        [here] Vérifiez que le disque de cet ordinateur n’est pas plein.
        [unnamed] Vérifiez que le disque de l’ordinateur n’est pas plein.
       *[other] Vérifiez que le disque de { $computer } n’est pas plein.
    }
removal_unfinished = { $computer ->
        [here] Une autorisation que vous avez révoquée s’applique peut-être encore sur cet ordinateur, car la révocation n’est pas terminée. Ce que vous avez autorisé sur des cartes d’approbation attend qu’elle le soit.
        [unnamed] Une autorisation que vous avez révoquée s’applique peut-être encore sur l’ordinateur, car la révocation n’est pas terminée. Ce que vous avez autorisé sur des cartes d’approbation attend qu’elle le soit.
       *[other] Une autorisation que vous avez révoquée s’applique peut-être encore sur { $computer }, car la révocation n’est pas terminée. Ce que vous avez autorisé sur des cartes d’approbation attend qu’elle le soit.
    }
    .help = { $computer ->
        [here] D’ici là, désactivez « { -browser-and-computer-use } ». Si cela dure plus de quelques minutes, redémarrez « { -connected-devices } ».
        [unnamed] D’ici là, désactivez « { -browser-and-computer-use } » sur l’ordinateur. Si cela dure plus de quelques minutes, redémarrez « { -connected-devices } ».
       *[other] D’ici là, désactivez « { -browser-and-computer-use } » sur { $computer }. Si cela dure plus de quelques minutes, redémarrez « { -connected-devices } ».
    }
deny_unread = { $computer ->
        [here] Quelque chose que vous avez interdit sur plusieurs ordinateurs n’est pas interdit sur cet ordinateur, car la version installée de « { -browser-and-computer-use } » ne peut pas lire l’interdiction.
        [unnamed] Quelque chose que vous avez interdit sur plusieurs ordinateurs n’est pas interdit sur l’un d’eux, car la version installée de « { -browser-and-computer-use } » ne peut pas lire l’interdiction.
       *[other] Quelque chose que vous avez interdit sur plusieurs ordinateurs n’est pas interdit sur { $computer }, car la version installée de « { -browser-and-computer-use } » ne peut pas lire l’interdiction.
    }
    .help = { $computer ->
        [here] Mettez « { -browser-and-computer-use } » à jour. D’ici là, désactivez cette fonction si aucun Fonso ne doit faire cela.
        [unnamed] Mettez « { -browser-and-computer-use } » à jour. D’ici là, désactivez cette fonction sur l’ordinateur concerné si aucun Fonso ne doit faire cela.
       *[other] Mettez « { -browser-and-computer-use } » à jour. D’ici là, désactivez cette fonction sur { $computer } si aucun Fonso ne doit faire cela.
    }
deny_of_another_group = { $computer ->
        [here] Quelque chose que vous avez interdit sur plusieurs ordinateurs n’est plus interdit sur cet ordinateur, car celui-ci ne fait plus partie de ce groupe d’ordinateurs.
        [unnamed] Quelque chose que vous avez interdit sur plusieurs ordinateurs n’est plus interdit sur l’ordinateur concerné, car il ne fait plus partie du groupe.
       *[other] Quelque chose que vous avez interdit sur plusieurs ordinateurs n’est plus interdit sur { $computer }, car { $computer } ne fait plus partie de ce groupe d’ordinateurs.
    }
    .help = { $computer ->
        [here] Si vous le voulez toujours, désactivez sur cet ordinateur la capacité de vos Fonsos à écrire et à envoyer des e-mails avec Apple Mail.
        [unnamed] Si vous le voulez toujours, désactivez sur l’ordinateur la capacité de vos Fonsos à écrire et à envoyer des e-mails avec Apple Mail.
       *[other] Si vous le voulez toujours, désactivez sur { $computer } la capacité de vos Fonsos à écrire et à envoyer des e-mails avec Apple Mail.
    }
deny_without_effect = { $computer ->
        [here] Quelque chose que vous avez interdit sur plusieurs ordinateurs n’est pas interdit sur cet ordinateur, ou seulement en partie.
        [unnamed] Quelque chose que vous avez interdit sur plusieurs ordinateurs n’est pas interdit sur l’un d’eux, ou seulement en partie.
       *[other] Quelque chose que vous avez interdit sur plusieurs ordinateurs n’est pas interdit sur { $computer }, ou seulement en partie.
    }
    .help = { $computer ->
        [here] Sur plusieurs ordinateurs à la fois, vous ne pouvez interdire que l’envoi d’e-mails avec Apple Mail, et seulement pour tous les comptes de messagerie ensemble. Pour le reste, révoquez l’autorisation ou désactivez la capacité sur cet ordinateur.
        [unnamed] Sur plusieurs ordinateurs à la fois, vous ne pouvez interdire que l’envoi d’e-mails avec Apple Mail, et seulement pour tous les comptes de messagerie ensemble. Pour le reste, révoquez l’autorisation ou désactivez la capacité sur l’ordinateur.
       *[other] Sur plusieurs ordinateurs à la fois, vous ne pouvez interdire que l’envoi d’e-mails avec Apple Mail, et seulement pour tous les comptes de messagerie ensemble. Pour le reste, révoquez l’autorisation ou désactivez la capacité sur { $computer }.
    }
permissions_were_open = { $computer ->
        [here] D’autres comptes de cet ordinateur pouvaient modifier vos autorisations enregistrées. Ce n’est plus possible.
        [unnamed] D’autres comptes de l’ordinateur pouvaient modifier vos autorisations enregistrées. Ce n’est plus possible.
       *[other] D’autres comptes de { $computer } pouvaient modifier vos autorisations enregistrées. Ce n’est plus possible.
    }
    .help = Passez vos autorisations en revue, car un autre compte les a peut-être modifiées.
signer_unread = { $computer ->
        [here] Si vous autorisez, interdisez ou révoquez quelque chose avec l’un de vos téléphones ou ordinateurs, cela ne s’applique peut-être pas encore sur cet ordinateur, car cette version de « { -browser-and-computer-use } » ne peut pas le vérifier.
        [unnamed] Si vous autorisez, interdisez ou révoquez quelque chose avec l’un de vos téléphones ou ordinateurs, cela ne s’applique peut-être pas encore sur l’un de vos ordinateurs, car cette version de « { -browser-and-computer-use } » ne peut pas le vérifier.
       *[other] Si vous autorisez, interdisez ou révoquez quelque chose avec l’un de vos téléphones ou ordinateurs, cela ne s’applique peut-être pas encore sur { $computer }, car cette version de « { -browser-and-computer-use } » ne peut pas le vérifier.
    }
    .help = { $computer ->
        [here] Mettez « { -browser-and-computer-use } » à jour. D’ici là, autorisez-le ou révoquez-le directement sur cet ordinateur.
        [unnamed] Mettez « { -browser-and-computer-use } » à jour. D’ici là, autorisez-le ou révoquez-le directement sur l’ordinateur.
       *[other] Mettez « { -browser-and-computer-use } » à jour. D’ici là, autorisez-le ou révoquez-le directement sur { $computer }.
    }
connected_devices_silent = { $computer ->
        [here] « { -connected-devices } » ne répond pas, donc cet ordinateur ne reçoit pas ce que vous autorisez, interdisez ou révoquez sur vos autres appareils.
        [unnamed] « { -connected-devices } » ne répond pas, donc l’ordinateur ne reçoit pas ce que vous autorisez, interdisez ou révoquez sur vos autres appareils.
       *[other] « { -connected-devices } » ne répond pas, donc { $computer } ne reçoit pas ce que vous autorisez, interdisez ou révoquez sur vos autres appareils.
    }
    .help = { $computer ->
        [here] En attendant, autorisez ou révoquez directement sur cet ordinateur. Si cela continue, redémarrez « { -connected-devices } ».
        [unnamed] En attendant, autorisez ou révoquez directement sur l’ordinateur. Si cela continue, redémarrez « { -connected-devices } ».
       *[other] En attendant, autorisez ou révoquez directement sur { $computer }. Si cela continue, redémarrez « { -connected-devices } ».
    }
permission_dated_ahead = { $computer ->
        [here] L’une de vos décisions d’autoriser, d’interdire ou de révoquer quelque chose ne s’applique pas encore sur cet ordinateur, car sa date est dans le futur.
        [unnamed] L’une de vos décisions d’autoriser, d’interdire ou de révoquer quelque chose ne s’applique pas encore sur l’ordinateur, car sa date est dans le futur.
       *[other] L’une de vos décisions d’autoriser, d’interdire ou de révoquer quelque chose ne s’applique pas encore sur { $computer }, car sa date est dans le futur.
    }
    .help = Vérifiez que les horloges de vos ordinateurs et de vos téléphones sont à l’heure.
message_service_unreachable = « { -browser-and-computer-use } » ne reçoit rien des autres parties de { -cortexkit } en ce moment, donc une autorisation que vous révoquez peut encore s’appliquer un certain temps.
    .help = { $computer ->
        [here] Si cela continue, redémarrez cet ordinateur.
        [unnamed] Si cela continue, redémarrez l’ordinateur.
       *[other] Si cela continue, redémarrez { $computer }.
    }
permission_files_unsafe = { $computer ->
        [here] Vos autorisations enregistrées ne s’appliquent pas en ce moment, car d’autres comptes de cet ordinateur pourraient les modifier.
        [unnamed] Vos autorisations enregistrées ne s’appliquent pas en ce moment, car d’autres comptes de l’ordinateur pourraient les modifier.
       *[other] Vos autorisations enregistrées ne s’appliquent pas en ce moment, car d’autres comptes de { $computer } pourraient les modifier.
    }
    .help = Laissez { -cortexkit } se vérifier lui-même. Il vous dira quoi faire.
permissions_unreadable = Vos autorisations enregistrées ne peuvent pas être lues, donc vos Fonsos vous redemandent ce que vous aviez déjà autorisé.
    .help = Laissez { -cortexkit } se vérifier lui-même. Il vous dira quoi faire.
removal_newer = { $computer ->
        [here] Ce que vous avez autorisé sur des cartes d’approbation ne s’applique pas sur cet ordinateur, car cette version de « { -browser-and-computer-use } » ne peut pas lire quelque chose que vous avez révoqué.
        [unnamed] Ce que vous avez autorisé sur des cartes d’approbation ne s’applique pas sur l’ordinateur, car cette version de « { -browser-and-computer-use } » ne peut pas lire quelque chose que vous avez révoqué.
       *[other] Ce que vous avez autorisé sur des cartes d’approbation ne s’applique pas sur { $computer }, car cette version de « { -browser-and-computer-use } » ne peut pas lire quelque chose que vous avez révoqué.
    }
    .help = Mettez « { -browser-and-computer-use } » à jour.
removal_not_saved = Ce que vous avez autorisé sur des cartes d’approbation ne s’applique pas pour l’instant, car l’une de vos révocations n’a pas pu être enregistrée.
    .help = { $computer ->
        [here] Vérifiez que le disque de cet ordinateur n’est pas plein.
        [unnamed] Vérifiez que le disque de l’ordinateur n’est pas plein.
       *[other] Vérifiez que le disque de { $computer } n’est pas plein.
    }
removals_unreachable = Ce que vous avez autorisé sur des cartes d’approbation ne s’applique pas pour l’instant, car « { -browser-and-computer-use } » n’arrive pas à savoir ce que vous avez révoqué.
    .help = { $computer ->
        [here] Si cela continue, redémarrez cet ordinateur.
        [unnamed] Si cela continue, redémarrez l’ordinateur.
       *[other] Si cela continue, redémarrez { $computer }.
    }
removals_still_checked = Ce que vous avez autorisé sur des cartes d’approbation ne s’applique pas pour l’instant, car « { -browser-and-computer-use } » vérifie encore ce que vous avez révoqué.
    .help = { $computer ->
        [here] Si cela continue, redémarrez cet ordinateur.
        [unnamed] Si cela continue, redémarrez l’ordinateur.
       *[other] Si cela continue, redémarrez { $computer }.
    }
permission_change_interrupted = Une modification de vos autorisations a été interrompue. Pour l’instant, vous ne pouvez donc rien autoriser ni révoquer pour les sites web et les applications.
    .help = Redémarrez « { -browser-and-computer-use } » pour terminer la modification. Si cela n’aide pas, demandez de l’aide sur cortexkit.io/support.
shared_permissions_unreadable = { $computer ->
        [here] Les autorisations partagées entre vos ordinateurs ne peuvent pas être lues, donc cet ordinateur n’en applique aucune. Si c’est un Mac, aucun Fonso ne peut non plus s’en servir pour envoyer des e-mails. Ce que vous avez interdit reste interdit.
        [unnamed] Les autorisations partagées entre vos ordinateurs ne peuvent pas être lues, donc l’ordinateur concerné n’en applique aucune. Si c’est un Mac, aucun Fonso ne peut non plus s’en servir pour envoyer des e-mails. Ce que vous avez interdit reste interdit.
       *[other] Les autorisations partagées entre vos ordinateurs ne peuvent pas être lues, donc { $computer } n’en applique aucune. Si c’est un Mac, aucun Fonso ne peut non plus s’en servir pour envoyer des e-mails. Ce que vous avez interdit reste interdit.
    }
    .help = Redémarrez « { -browser-and-computer-use } ». Si cela n’aide pas, demandez de l’aide sur cortexkit.io/support.
shared_permissions_newer = { $computer ->
        [here] Une version plus récente de « { -browser-and-computer-use } » a enregistré les autorisations partagées entre vos ordinateurs, donc cet ordinateur n’en applique aucune. Si c’est un Mac, aucun Fonso ne peut non plus s’en servir pour envoyer des e-mails. Ce que vous avez interdit reste interdit.
        [unnamed] Une version plus récente de « { -browser-and-computer-use } » a enregistré les autorisations partagées entre vos ordinateurs, donc l’ordinateur concerné n’en applique aucune. Si c’est un Mac, aucun Fonso ne peut non plus s’en servir pour envoyer des e-mails. Ce que vous avez interdit reste interdit.
       *[other] Une version plus récente de « { -browser-and-computer-use } » a enregistré les autorisations partagées entre vos ordinateurs, donc { $computer } n’en applique aucune. Si c’est un Mac, aucun Fonso ne peut non plus s’en servir pour envoyer des e-mails. Ce que vous avez interdit reste interdit.
    }
    .help = Mettez « { -browser-and-computer-use } » à jour.
shared_permissions_not_opened = { $computer ->
        [here] Les autorisations partagées entre vos ordinateurs n’ont pas pu être enregistrées, donc cet ordinateur n’en applique aucune. Si c’est un Mac, aucun Fonso ne peut non plus s’en servir pour envoyer des e-mails. Ce que vous avez interdit reste interdit.
        [unnamed] Les autorisations partagées entre vos ordinateurs n’ont pas pu être enregistrées, donc l’ordinateur concerné n’en applique aucune. Si c’est un Mac, aucun Fonso ne peut non plus s’en servir pour envoyer des e-mails. Ce que vous avez interdit reste interdit.
       *[other] Les autorisations partagées entre vos ordinateurs n’ont pas pu être enregistrées, donc { $computer } n’en applique aucune. Si c’est un Mac, aucun Fonso ne peut non plus s’en servir pour envoyer des e-mails. Ce que vous avez interdit reste interdit.
    }
    .help = { $computer ->
        [here] Vérifiez que le disque de cet ordinateur n’est pas plein. Un nouvel essai se fera automatiquement.
        [unnamed] Vérifiez que le disque de l’ordinateur n’est pas plein. Un nouvel essai se fera automatiquement.
       *[other] Vérifiez que le disque de { $computer } n’est pas plein. Un nouvel essai se fera automatiquement.
    }
shared_permissions_missing = { $computer ->
        [here] Les autorisations partagées entre vos ordinateurs manquent sur cet ordinateur, donc aucune ne s’y applique. Si c’est un Mac, aucun Fonso ne peut non plus s’en servir pour envoyer des e-mails. Ce que vous avez interdit reste interdit.
        [unnamed] Les autorisations partagées entre vos ordinateurs manquent sur l’ordinateur concerné, donc aucune ne s’y applique. Si c’est un Mac, aucun Fonso ne peut non plus s’en servir pour envoyer des e-mails. Ce que vous avez interdit reste interdit.
       *[other] Les autorisations partagées entre vos ordinateurs manquent sur { $computer }, donc aucune ne s’y applique. Si c’est un Mac, aucun Fonso ne peut non plus s’en servir pour envoyer des e-mails. Ce que vous avez interdit reste interdit.
    }
    .help = Si cela dure plus de quelques minutes, redémarrez « { -connected-devices } ».
shared_permissions_paused = { $computer ->
        [here] Cet ordinateur ne sait pas encore s’il a manqué une modification faite sur un autre de vos ordinateurs. En attendant, les autorisations partagées entre vos ordinateurs ne s’appliquent pas sur cet ordinateur et les Fonsos vous redemandent votre accord.
        [unnamed] L’ordinateur concerné ne sait pas encore s’il a manqué une modification faite sur un autre de vos ordinateurs. En attendant, les autorisations partagées entre vos ordinateurs ne s’appliquent pas sur cet ordinateur et les Fonsos vous redemandent votre accord.
       *[other] L’ordinateur { $computer } ne sait pas encore s’il a manqué une modification faite sur un autre de vos ordinateurs. En attendant, les autorisations partagées entre vos ordinateurs ne s’appliquent pas sur cet ordinateur et les Fonsos vous redemandent votre accord.
    }
    .help = Si cela dure, la page « Ordinateurs » d’Alfonso indique pourquoi.
email_still_handed_over = Ce que vous avez autorisé sur des cartes d’approbation ne s’applique pas pour l’instant, car Apple Mail est encore occupé par un e-mail.
    .help = { $computer ->
        [here] Si cela dure plus de quelques minutes, quittez Mail sur cet ordinateur, puis ouvrez-le à nouveau.
        [unnamed] Si cela dure plus de quelques minutes, quittez Mail sur l’ordinateur, puis ouvrez-le à nouveau.
       *[other] Si cela dure plus de quelques minutes, quittez Mail sur { $computer }, puis ouvrez-le à nouveau.
    }
deleted_fonso_browser_left = { $computer ->
        [here] Le navigateur d’un Fonso supprimé n’a pas encore pu être retiré, donc ses sessions sont peut-être encore sur cet ordinateur.
        [unnamed] Le navigateur d’un Fonso supprimé n’a pas encore pu être retiré, donc ses sessions sont peut-être encore sur l’ordinateur.
       *[other] Le navigateur d’un Fonso supprimé n’a pas encore pu être retiré, donc ses sessions sont peut-être encore sur { $computer }.
    }
    .help = { $computer ->
        [here] Redémarrez cet ordinateur. Un nouvel essai se fera alors.
        [unnamed] Redémarrez l’ordinateur. Un nouvel essai se fera alors.
       *[other] Redémarrez { $computer }. Un nouvel essai se fera alors.
    }
mail_text_left_no_permission = Le texte d’un e-mail est peut-être resté dans Mail, et Alfonso n’a pas le droit de le retirer.
    .help = { $computer ->
        [here] Supprimez la signature « Alfonso temporary text » dans Mail sur cet ordinateur.
        [unnamed] Supprimez la signature « Alfonso temporary text » dans Mail sur l’ordinateur.
       *[other] Supprimez la signature « Alfonso temporary text » dans Mail sur { $computer }.
    }
mail_text_left = Le texte d’un e-mail est peut-être resté dans Mail, comme signature « Alfonso temporary text ».
    .help = { $computer ->
        [here] Ouvrez Mail sur cet ordinateur, et Alfonso retirera la signature.
        [unnamed] Ouvrez Mail sur l’ordinateur, et Alfonso retirera la signature.
       *[other] Ouvrez Mail sur { $computer }, et Alfonso retirera la signature.
    }
mail_limits_damaged = « { -browser-and-computer-use } » ne peut pas lire les limites de l’accès à Apple Mail. Les Fonsos ne peuvent pas utiliser les capacités d’Apple Mail.
    .help = Demandez de l’aide sur cortexkit.io/support.
mail_limits_newer = Une version plus récente a enregistré les limites de l’accès à Apple Mail.
    .help = Mettez « { -browser-and-computer-use } » à jour.
service_too_old = { -cortexkit } est trop ancien pour « { -browser-and-computer-use } », donc certaines choses ne fonctionnent pas.
    .help = Mettez { -cortexkit } à jour.
settings_refused = « { -browser-and-computer-use } » ne peut pas utiliser ses réglages et refuse tout ce que demandent vos Fonsos.
    .help = Regardez ce qui ne va pas dans ces réglages.
settings_missing = « { -browser-and-computer-use } » n’a pas encore reçu ses réglages. D’ici là, il refuse tout ce que demandent vos Fonsos.
    .help = Si cela continue, regardez pourquoi ils manquent.
still_starting = « { -browser-and-computer-use } » met longtemps à démarrer. D’ici là, il refuse tout ce que demandent vos Fonsos.
    .help = Si cela continue, regardez s’il attend ses réglages.
moves_unreadable = « { -browser-and-computer-use } » refuse tout ce que demandent vos Fonsos, car il ne peut pas lire quels Fonsos ont été déplacés vers un autre ordinateur.
    .help = Si cela continue, demandez de l’aide sur cortexkit.io/support.
activity_not_saved = Ce que font vos Fonsos dans les navigateurs et les applications ne peut pas être inscrit dans le journal. Ils peuvent continuer à travailler.
    .help = { $computer ->
        [here] Vérifiez que le disque de cet ordinateur n’est pas plein.
        [unnamed] Vérifiez que le disque de l’ordinateur n’est pas plein.
       *[other] Vérifiez que le disque de { $computer } n’est pas plein.
    }
calls_not_saved = « { -browser-and-computer-use } » refuse tout ce que demandent vos Fonsos, car il ne peut rien enregistrer à ce sujet.
    .help = Si cela continue, libérez de la place sur le disque et redémarrez « { -browser-and-computer-use } ». Si cela n’aide pas, laissez { -cortexkit } se vérifier lui-même.
cards_newer = Vos Fonsos ne peuvent rien vous demander de nouveau, car une version plus récente de « { -browser-and-computer-use } » a enregistré la liste des cartes d’approbation ouvertes.
    .help = Mettez « { -browser-and-computer-use } » à jour.
cards_unreadable = Vos Fonsos ne peuvent rien vous demander de nouveau, car la liste des cartes d’approbation ouvertes ne peut pas être lue.
    .help = Laissez { -cortexkit } se vérifier lui-même. Il vous dira quoi faire.
chrome_not_listened = { $computer ->
        [here] Vos Fonsos n’ont pas accès à votre Chrome sur cet ordinateur, car la connexion avec l’extension Alfonso n’a pas pu être établie.
        [unnamed] Vos Fonsos n’ont pas accès à votre Chrome sur l’ordinateur, car la connexion avec l’extension Alfonso n’a pas pu être établie.
       *[other] Vos Fonsos n’ont pas accès à votre Chrome sur { $computer }, car la connexion avec l’extension Alfonso n’a pas pu être établie.
    }
    .help = { $computer ->
        [here] Si cela continue, redémarrez cet ordinateur.
        [unnamed] Si cela continue, redémarrez l’ordinateur.
       *[other] Si cela continue, redémarrez { $computer }.
    }
private_record_unreadable = « { -browser-and-computer-use } » ne peut pas lire dans quelles discussions quelque chose de privé est apparu, comme un e-mail. Pour l’instant, toutes les discussions sont considérées comme privées, donc on vous demandera peut-être votre accord avant d’en envoyer une à un fournisseur d’IA.
    .help = Laissez { -cortexkit } se vérifier lui-même. Il vous dira quoi faire.
computer_id_missing = { $computer ->
        [here] L’identifiant de cet ordinateur ne peut pas être lu, donc les autorisations ne peuvent être ni enregistrées ni révoquées durablement.
        [unnamed] L’identifiant de l’ordinateur ne peut pas être lu, donc les autorisations ne peuvent être ni enregistrées ni révoquées durablement.
       *[other] L’identifiant de { $computer } ne peut pas être lu, donc les autorisations ne peuvent être ni enregistrées ni révoquées durablement.
    }
    .help = { $computer ->
        [here] Redémarrez cet ordinateur. Si cela n’aide pas, demandez de l’aide sur cortexkit.io/support.
        [unnamed] Redémarrez l’ordinateur. Si cela n’aide pas, demandez de l’aide sur cortexkit.io/support.
       *[other] Redémarrez { $computer }. Si cela n’aide pas, demandez de l’aide sur cortexkit.io/support.
    }
shared_permissions_nearly_full = Il n’y a presque plus de place pour modifier les autorisations partagées entre vos ordinateurs. Pour l’instant, tout fonctionne.
    .help = Révoquer des autorisations ne libère pas de place. Demandez de l’aide sur cortexkit.io/support avant qu’il n’y en ait plus du tout.
action_doesnt_end = Une action dans une application ou un navigateur ne se termine pas, donc les suivantes devront peut-être attendre.
    .help = Si cela dure plus de quelques minutes, redémarrez « { -browser-and-computer-use } ».
action_takes_long = Une action d’un Fonso dans une application ou un navigateur prend beaucoup plus de temps que d’habitude, donc d’autres devront peut-être attendre.
    .help = Si elle ne se termine pas, redémarrez « { -browser-and-computer-use } ».
answers_slowly = « { -browser-and-computer-use } » répond lentement en ce moment, donc vos Fonsos devront peut-être attendre.
    .help = Si cela dure plus de quelques minutes, redémarrez « { -browser-and-computer-use } ».
saves_slowly = « { -browser-and-computer-use } » n’enregistre que très lentement, donc certaines actions de vos Fonsos sont refusées.
    .help = { $computer ->
        [here] Si cela continue, vérifiez que le disque n’est pas plein et redémarrez cet ordinateur.
        [unnamed] Si cela continue, vérifiez que le disque n’est pas plein et redémarrez l’ordinateur.
       *[other] Si cela continue, vérifiez que le disque n’est pas plein et redémarrez { $computer }.
    }
abilities_being_checked = La liste des capacités installées est en cours de vérification.
    .help = Réessayez dans un instant.
ability_changed = Cette capacité, ou ce que vous pouvez choisir pour elle, a changé entre-temps.
    .help = Regardez-la à nouveau avant de l’activer.
ability_copy_invalid = Cette capacité ne fonctionne pas, car ses fichiers manquent ou ont été modifiés.
    .help = Retirez la capacité, puis installez-la à nouveau.
ability_host_unavailable = Cette version de « { -browser-and-computer-use } » ne peut utiliser que les capacités intégrées, pas celles qui sont installées à part.
    .help = Utilisez une capacité intégrée ou mettez « { -browser-and-computer-use } » à jour.
ability_not_installed = Cette capacité n’est plus installée.
    .help = Installez-la à nouveau si vous voulez toujours l’utiliser.
ability_permissions_newer = Une version plus récente de « { -browser-and-computer-use } » a enregistré quelles capacités sont activées, mais la version en cours d’utilisation ne peut pas lire cette liste.
    .help = Mettez « { -browser-and-computer-use } » à jour.
ability_permissions_not_saved = La modification n’a pas pu être enregistrée.
    .help = { $computer ->
        [here] Vérifiez que le disque de cet ordinateur n’est pas plein. Regardez ensuite si la capacité est activée ou désactivée.
        [unnamed] Vérifiez que le disque de l’ordinateur n’est pas plein. Regardez ensuite si la capacité est activée ou désactivée.
       *[other] Vérifiez que le disque de { $computer } n’est pas plein. Regardez ensuite si la capacité est activée ou désactivée.
    }
ability_permissions_unreadable = « { -browser-and-computer-use } » ne peut pas lire quelles capacités sont activées, donc aucune ne peut être utilisée, activée ou désactivée.
    .help = Laissez { -cortexkit } se vérifier lui-même. Il vous dira quoi faire.
ability_unknown = { $computer ->
        [here] Cette capacité n’existe pas sur cet ordinateur.
        [unnamed] Cette capacité n’existe pas sur l’ordinateur.
       *[other] Cette capacité n’existe pas sur { $computer }.
    }
    .help = Regardez à nouveau la liste des capacités.
ability_version_revoked = L’éditeur a retiré cette version de la capacité.
    .help = Retirez la capacité ou installez une version corrigée.
address_invalid = Il faut une seule adresse e-mail, écrite en entier.
    .help = Saisissez une seule adresse e-mail, par exemple billing@example.com.
address_taken = Un autre Fonso a déjà cette adresse.
    .help = Saisissez-en une autre, ou désactivez d’abord la capacité pour l’autre Fonso.
nothing_to_pick = { $computer ->
        [here] Il n’y a rien sur cet ordinateur que vous puissiez choisir pour cette capacité.
        [unnamed] Il n’y a rien sur l’ordinateur que vous puissiez choisir pour cette capacité.
       *[other] Il n’y a rien sur { $computer } que vous puissiez choisir pour cette capacité.
    }
    .help = Ajoutez d’abord quelque chose, par exemple un calendrier. Puis réessayez.
platform_unlisted = { $computer ->
        [here] L’éditeur ne propose pas cette capacité pour le système de cet ordinateur.
        [unnamed] L’éditeur ne propose pas cette capacité pour le système de l’ordinateur.
       *[other] L’éditeur ne propose pas cette capacité pour le système de { $computer }.
    }
    .help = Utilisez-la sur un ordinateur compatible.
reach_unenforceable = { $computer ->
        [here] « { -browser-and-computer-use } » ne peut pas garantir que cette capacité n’utilise sur cet ordinateur que les applications et les sites web autorisés. Elle reste donc désactivée.
        [unnamed] « { -browser-and-computer-use } » ne peut pas garantir que cette capacité n’utilise sur l’ordinateur que les applications et les sites web autorisés. Elle reste donc désactivée.
       *[other] « { -browser-and-computer-use } » ne peut pas garantir que cette capacité n’utilise sur { $computer } que les applications et les sites web autorisés. Elle reste donc désactivée.
    }
    .help = Utilisez cette capacité sur un autre ordinateur.
mail_may_still_finish = Ce que vous avez désactivé ou révoqué ne compte plus. Tout au plus, un e-mail qu’Apple Mail avait déjà reçu sera encore envoyé ou enregistré comme brouillon.
records_not_moved = { $computer ->
        [here] Le journal des actions récentes sur cet ordinateur ne peut être ni lu ni déplacé. Rien n’est donc restauré depuis une sauvegarde, et tout reste en l’état.
        [unnamed] Le journal des actions récentes sur l’un de vos ordinateurs ne peut être ni lu ni déplacé. Rien n’est donc restauré depuis une sauvegarde, et tout reste en l’état.
       *[other] Le journal des actions récentes sur { $computer } ne peut être ni lu ni déplacé. Rien n’est donc restauré depuis une sauvegarde, et tout reste en l’état.
    }
    .help = Vérifiez que le disque n’est pas plein, redémarrez « { -browser-and-computer-use } » et réessayez.
store_setup_needed = { $store ->
        [calendar] « { -browser-and-computer-use } » n’a pas encore le droit de lire vos calendriers.
        [contacts] « { -browser-and-computer-use } » n’a pas encore le droit de lire vos contacts.
        [mail] « { -browser-and-computer-use } » n’a pas encore le droit de lire vos e-mails.
        [messages] « { -browser-and-computer-use } » n’a pas encore le droit de lire vos discussions dans « Messages ».
        [notes] « { -browser-and-computer-use } » n’a pas encore le droit de lire vos notes dans « Notes ».
        [reminders] « { -browser-and-computer-use } » n’a pas encore le droit de lire vos rappels.
       *[other] « { -browser-and-computer-use } » n’a pas encore le droit de lire cela.
    }
    .help = { $computer ->
        [here] Accordez cet accès directement sur cet ordinateur, puis réessayez.
        [unnamed] Accordez cet accès directement sur l’ordinateur, puis réessayez.
       *[other] Accordez cet accès directement sur { $computer }, puis réessayez.
    }
store_setup_declined = { $store ->
        [calendar] L’accès à vos calendriers n’a pas été accordé à « { -browser-and-computer-use } ».
        [contacts] L’accès à vos contacts n’a pas été accordé à « { -browser-and-computer-use } ».
        [mail] L’accès à vos e-mails n’a pas été accordé à « { -browser-and-computer-use } ».
        [messages] L’accès à vos discussions dans « Messages » n’a pas été accordé à « { -browser-and-computer-use } ».
        [notes] L’accès à vos notes dans « Notes » n’a pas été accordé à « { -browser-and-computer-use } ».
        [reminders] L’accès à vos rappels n’a pas été accordé à « { -browser-and-computer-use } ».
       *[other] L’accès à cela n’a pas été accordé à « { -browser-and-computer-use } ».
    }
    .help = { $computer ->
        [here] Accordez cet accès dans les réglages du système de cet ordinateur, puis réessayez.
        [unnamed] Accordez cet accès dans les réglages du système de l’ordinateur, puis réessayez.
       *[other] Accordez cet accès dans les réglages du système de { $computer }, puis réessayez.
    }
store_slow = { $store ->
        [calendar] La lecture de vos calendriers a pris trop de temps.
        [contacts] La lecture de vos contacts a pris trop de temps.
        [mail] La lecture de vos e-mails a pris trop de temps.
        [messages] La lecture de vos discussions dans « Messages » a pris trop de temps.
        [notes] La lecture de vos notes dans « Notes » a pris trop de temps.
        [reminders] La lecture de vos rappels a pris trop de temps.
       *[other] La lecture de cela a pris trop de temps.
    }
    .help = Réessayez dans un instant.
store_unsupported = { $computer ->
        [here] { $store ->
            [calendar] Vos calendriers ne peuvent pas être lus avec le système de cet ordinateur.
            [contacts] Vos contacts ne peuvent pas être lus avec le système de cet ordinateur.
            [mail] Vos e-mails ne peuvent pas être lus avec le système de cet ordinateur.
            [messages] Vos discussions dans « Messages » ne peuvent pas être lues avec le système de cet ordinateur.
            [notes] Vos notes dans « Notes » ne peuvent pas être lues avec le système de cet ordinateur.
            [reminders] Vos rappels ne peuvent pas être lus avec le système de cet ordinateur.
           *[other] Cela ne peut pas être lu avec le système de cet ordinateur.
        }
        [unnamed] { $store ->
            [calendar] Vos calendriers ne peuvent pas être lus avec le système de l’ordinateur.
            [contacts] Vos contacts ne peuvent pas être lus avec le système de l’ordinateur.
            [mail] Vos e-mails ne peuvent pas être lus avec le système de l’ordinateur.
            [messages] Vos discussions dans « Messages » ne peuvent pas être lues avec le système de l’ordinateur.
            [notes] Vos notes dans « Notes » ne peuvent pas être lues avec le système de l’ordinateur.
            [reminders] Vos rappels ne peuvent pas être lus avec le système de l’ordinateur.
           *[other] Cela ne peut pas être lu avec le système de l’ordinateur.
        }
       *[other] { $store ->
            [calendar] Vos calendriers ne peuvent pas être lus avec le système de { $computer }.
            [contacts] Vos contacts ne peuvent pas être lus avec le système de { $computer }.
            [mail] Vos e-mails ne peuvent pas être lus avec le système de { $computer }.
            [messages] Vos discussions dans « Messages » ne peuvent pas être lues avec le système de { $computer }.
            [notes] Vos notes dans « Notes » ne peuvent pas être lues avec le système de { $computer }.
            [reminders] Vos rappels ne peuvent pas être lus avec le système de { $computer }.
           *[other] Cela ne peut pas être lu avec le système de { $computer }.
        }
    }
    .help = Une mise à jour du système aidera peut-être. Sinon, utilisez un autre ordinateur.
store_format_unknown = { $store ->
        [calendar] Vos calendriers ne peuvent pas être lus, car cette version de « { -browser-and-computer-use } » ne sait pas comment ils sont enregistrés.
        [contacts] Vos contacts ne peuvent pas être lus, car cette version de « { -browser-and-computer-use } » ne sait pas comment ils sont enregistrés.
        [mail] Vos e-mails ne peuvent pas être lus, car cette version de « { -browser-and-computer-use } » ne sait pas comment ils sont enregistrés.
        [messages] Vos discussions dans « Messages » ne peuvent pas être lues, car cette version de « { -browser-and-computer-use } » ne sait pas comment elles sont enregistrées.
        [notes] Vos notes dans « Notes » ne peuvent pas être lues, car cette version de « { -browser-and-computer-use } » ne sait pas comment elles sont enregistrées.
        [reminders] Vos rappels ne peuvent pas être lus, car cette version de « { -browser-and-computer-use } » ne sait pas comment ils sont enregistrés.
       *[other] Cela ne peut pas être lu, car cette version de « { -browser-and-computer-use } » ne sait pas comment c’est enregistré.
    }
    .help = Mettez « { -browser-and-computer-use } » à jour.
store_failed = { $store ->
        [calendar] Vos calendriers ne peuvent pas être lus en ce moment.
        [contacts] Vos contacts ne peuvent pas être lus en ce moment.
        [mail] Vos e-mails ne peuvent pas être lus en ce moment.
        [messages] Vos discussions dans « Messages » ne peuvent pas être lues en ce moment.
        [notes] Vos notes dans « Notes » ne peuvent pas être lues en ce moment.
        [reminders] Vos rappels ne peuvent pas être lus en ce moment.
       *[other] Cela ne peut pas être lu en ce moment.
    }
    .help = Réessayez dans un instant. Si cela continue, vérifiez que l’application qui contient ces données fonctionne encore.
reader_unverified = { $store ->
        [calendar] Vos calendriers ne peuvent pas être lus, car un composant de « { -browser-and-computer-use } » ne correspond pas à cette version.
        [contacts] Vos contacts ne peuvent pas être lus, car un composant de « { -browser-and-computer-use } » ne correspond pas à cette version.
        [mail] Vos e-mails ne peuvent pas être lus, car un composant de « { -browser-and-computer-use } » ne correspond pas à cette version.
        [messages] Vos discussions dans « Messages » ne peuvent pas être lues, car un composant de « { -browser-and-computer-use } » ne correspond pas à cette version.
        [notes] Vos notes dans « Notes » ne peuvent pas être lues, car un composant de « { -browser-and-computer-use } » ne correspond pas à cette version.
        [reminders] Vos rappels ne peuvent pas être lus, car un composant de « { -browser-and-computer-use } » ne correspond pas à cette version.
       *[other] Cela ne peut pas être lu, car un composant de « { -browser-and-computer-use } » ne correspond pas à cette version.
    }
    .help = Mettez « { -browser-and-computer-use } » à jour ou installez-le à nouveau.
mail_missing = { $computer ->
        [here] Il n’y a pas d’e-mails dans Apple Mail sur cet ordinateur.
        [unnamed] Il n’y a pas d’e-mails dans Apple Mail sur l’ordinateur.
       *[other] Il n’y a pas d’e-mails dans Apple Mail sur { $computer }.
    }
    .help = { $computer ->
        [here] Ouvrez Mail sur cet ordinateur, ajoutez un compte de messagerie et attendez que vos e-mails soient là. Puis réessayez.
        [unnamed] Ouvrez Mail sur l’ordinateur, ajoutez un compte de messagerie et attendez que vos e-mails soient là. Puis réessayez.
       *[other] Ouvrez Mail sur { $computer }, ajoutez un compte de messagerie et attendez que vos e-mails soient là. Puis réessayez.
    }
messages_missing = { $computer ->
        [here] Il n’y a pas de discussions dans « Messages » sur cet ordinateur.
        [unnamed] Il n’y a pas de discussions dans « Messages » sur l’ordinateur.
       *[other] Il n’y a pas de discussions dans « Messages » sur { $computer }.
    }
    .help = { $computer ->
        [here] Ouvrez « Messages » sur cet ordinateur, connectez-vous et attendez que vos discussions soient là. Puis réessayez.
        [unnamed] Ouvrez « Messages » sur l’ordinateur, connectez-vous et attendez que vos discussions soient là. Puis réessayez.
       *[other] Ouvrez « Messages » sur { $computer }, connectez-vous et attendez que vos discussions soient là. Puis réessayez.
    }
calendar_missing = { $computer ->
        [here] Il n’y a sur cet ordinateur aucun calendrier qui puisse être lu.
        [unnamed] Il n’y a sur l’ordinateur aucun calendrier qui puisse être lu.
       *[other] Il n’y a sur { $computer } aucun calendrier qui puisse être lu.
    }
    .help = Installez GNOME Calendar ou Evolution et ajoutez un calendrier. Puis réessayez.
reminders_missing = { $computer ->
        [here] Il n’y a sur cet ordinateur aucune liste de tâches qui puisse être lue.
        [unnamed] Il n’y a sur l’ordinateur aucune liste de tâches qui puisse être lue.
       *[other] Il n’y a sur { $computer } aucune liste de tâches qui puisse être lue.
    }
    .help = Installez Evolution et ajoutez une liste de tâches. Puis réessayez.
contacts_missing = { $computer ->
        [here] Il n’y a sur cet ordinateur aucun carnet d’adresses qui puisse être lu.
        [unnamed] Il n’y a sur l’ordinateur aucun carnet d’adresses qui puisse être lu.
       *[other] Il n’y a sur { $computer } aucun carnet d’adresses qui puisse être lu.
    }
    .help = Installez GNOME Contacts ou Evolution et ajoutez un carnet d’adresses. Puis réessayez.
check_declined = La réponse à « Confirmez que c’est vous » a été non, ou la vérification a échoué trop souvent.
    .help = Réessayez si vous voulez toujours activer la capacité.
check_not_completed = La fenêtre « Confirmez que c’est vous » a été fermée ou est restée sans réponse trop longtemps.
    .help = Réessayez et répondez à la question.
check_unavailable = { $computer ->
        [here] « Confirmez que c’est vous » ne peut pas s’afficher sur cet ordinateur en ce moment.
        [unnamed] « Confirmez que c’est vous » ne peut pas s’afficher sur l’ordinateur en ce moment.
       *[other] « Confirmez que c’est vous » ne peut pas s’afficher sur { $computer } en ce moment.
    }
    .help = { $computer ->
        [here] Si l’écran de cet ordinateur est verrouillé, déverrouillez-le. Puis réessayez.
        [unnamed] Si l’écran de l’ordinateur est verrouillé, déverrouillez-le. Puis réessayez.
       *[other] Si l’écran de { $computer } est verrouillé, déverrouillez-le. Puis réessayez.
    }
check_failed = « Confirmez que c’est vous » n’a pas pu s’afficher à cause d’une erreur de notre part.
    .help = Réessayez. Si cela continue, regardez s’il existe une version plus récente.
deny_needs_your_device = Vous avez interdit cela sur plusieurs de vos ordinateurs, donc vous ne pouvez pas simplement lever cette interdiction.
    .help = Choisissez « Autoriser à nouveau » et confirmez que c’est vous.
email_permissions_unavailable = Ce que vous avez autorisé ou interdit pour l’envoi d’e-mails ne peut être ni lu ni modifié en ce moment.
    .help = { $computer ->
        [here] Vérifiez que le disque de cet ordinateur n’est pas plein. Puis réessayez.
        [unnamed] Vérifiez que le disque de l’ordinateur n’est pas plein. Puis réessayez.
       *[other] Vérifiez que le disque de { $computer } n’est pas plein. Puis réessayez.
    }
permission_gone = Cette autorisation n’existe plus, ou elle ne vaut que sur un seul ordinateur.
    .help = Regardez à nouveau vos autorisations.
permission_not_removed = La révocation n’a pas pu être enregistrée, donc cette autorisation s’applique peut-être encore.
    .help = { $computer ->
        [here] Vérifiez que le disque de cet ordinateur n’est pas plein, puis réessayez. Si cela n’aide pas, demandez de l’aide sur cortexkit.io/support.
        [unnamed] Vérifiez que le disque de l’ordinateur n’est pas plein, puis réessayez. Si cela n’aide pas, demandez de l’aide sur cortexkit.io/support.
       *[other] Vérifiez que le disque de { $computer } n’est pas plein, puis réessayez. Si cela n’aide pas, demandez de l’aide sur cortexkit.io/support.
    }
shared_permission_unusable = { $computer ->
        [here] Cette autorisation est partagée entre vos ordinateurs, mais cet ordinateur ne peut pas l’utiliser.
        [unnamed] Cette autorisation est partagée entre vos ordinateurs, mais l’un d’eux ne peut pas l’utiliser.
       *[other] Cette autorisation est partagée entre vos ordinateurs, mais { $computer } ne peut pas l’utiliser.
    }
    .help = { $computer ->
        [here] Vérifiez que cet ordinateur est toujours connecté à vos autres ordinateurs.
        [unnamed] Vérifiez que l’ordinateur est toujours connecté à vos autres ordinateurs.
       *[other] Vérifiez que { $computer } est toujours connecté à vos autres ordinateurs.
    }
data_newer = { $computer ->
        [here] Une version plus récente de « { -browser-and-computer-use } » a enregistré ses données sur cet ordinateur, mais la version en cours d’utilisation ne peut pas les ouvrir.
        [unnamed] Une version plus récente de « { -browser-and-computer-use } » a enregistré ses données sur l’ordinateur, mais la version en cours d’utilisation ne peut pas les ouvrir.
       *[other] Une version plus récente de « { -browser-and-computer-use } » a enregistré ses données sur { $computer }, mais la version en cours d’utilisation ne peut pas les ouvrir.
    }
    .help = Mettez « { -browser-and-computer-use } » à jour.
data_unreadable = { $computer ->
        [here] « { -browser-and-computer-use } » ne peut pas lire une partie de ses données sur cet ordinateur, par exemple des autorisations. Il refuse donc certaines choses que demandent vos Fonsos. Ce que vous avez interdit reste interdit.
        [unnamed] « { -browser-and-computer-use } » ne peut pas lire une partie de ses données sur l’ordinateur, par exemple des autorisations. Il refuse donc certaines choses que demandent vos Fonsos. Ce que vous avez interdit reste interdit.
       *[other] « { -browser-and-computer-use } » ne peut pas lire une partie de ses données sur { $computer }, par exemple des autorisations. Il refuse donc certaines choses que demandent vos Fonsos. Ce que vous avez interdit reste interdit.
    }
    .help = Restaurez « { -browser-and-computer-use } » depuis une sauvegarde.
data_folder_open = { $computer ->
        [here] D’autres comptes de cet ordinateur peuvent lire ce que « { -browser-and-computer-use } » a enregistré.
        [unnamed] D’autres comptes de l’ordinateur peuvent lire ce que « { -browser-and-computer-use } » a enregistré.
       *[other] D’autres comptes de { $computer } peuvent lire ce que « { -browser-and-computer-use } » a enregistré.
    }
    .help = Laissez { -cortexkit } se vérifier lui-même. Il peut l’empêcher à l’avenir.
permission_folder_unsafe = { $computer ->
        [here] Vos autorisations enregistrées ne s’appliquent pas en ce moment, car d’autres comptes de cet ordinateur pourraient les modifier.
        [unnamed] Vos autorisations enregistrées ne s’appliquent pas en ce moment, car d’autres comptes de l’ordinateur pourraient les modifier.
       *[other] Vos autorisations enregistrées ne s’appliquent pas en ce moment, car d’autres comptes de { $computer } pourraient les modifier.
    }
    .help = { $folder ->
        [missing] Faites en sorte que seul votre compte puisse modifier le dossier où elles sont enregistrées. Redémarrez ensuite « { -browser-and-computer-use } ».
       *[other] Faites en sorte que seul votre compte puisse modifier { $folder }. Redémarrez ensuite « { -browser-and-computer-use } ».
    }
fonso_browser_moved = { $computer ->
        [here] Vos Fonsos ne peuvent pas ouvrir leur navigateur sur cet ordinateur, car le dossier du navigateur a été déplacé ou restauré depuis une sauvegarde.
        [unnamed] Vos Fonsos ne peuvent pas ouvrir leur navigateur sur l’ordinateur, car le dossier du navigateur a été déplacé ou restauré depuis une sauvegarde.
       *[other] Vos Fonsos ne peuvent pas ouvrir leur navigateur sur { $computer }, car le dossier du navigateur a été déplacé ou restauré depuis une sauvegarde.
    }
    .help = Demandez à un Fonso d’utiliser son navigateur. Vous recevrez une carte d’approbation où vous pourrez indiquer que le dossier est le bon.
calendar_reader_missing = { $computer ->
        [here] Il manque un composant de « { -browser-and-computer-use } » sur cet ordinateur, donc vos Fonsos ne peuvent pas lire vos calendriers, vos rappels ni vos contacts.
        [unnamed] Il manque un composant de « { -browser-and-computer-use } » sur l’ordinateur, donc vos Fonsos ne peuvent pas lire vos calendriers, vos rappels ni vos contacts.
       *[other] Il manque un composant de « { -browser-and-computer-use } » sur { $computer }, donc vos Fonsos ne peuvent pas lire vos calendriers, vos rappels ni vos contacts.
    }
    .help = Relancez l’installation de « { -browser-and-computer-use } ». Cela remet en place le composant manquant.
mail_reader_missing = { $computer ->
        [here] Il manque un composant de « { -browser-and-computer-use } » sur cet ordinateur, donc vos Fonsos ne peuvent pas lire vos e-mails ni vos discussions dans « Messages ».
        [unnamed] Il manque un composant de « { -browser-and-computer-use } » sur l’ordinateur, donc vos Fonsos ne peuvent pas lire vos e-mails ni vos discussions dans « Messages ».
       *[other] Il manque un composant de « { -browser-and-computer-use } » sur { $computer }, donc vos Fonsos ne peuvent pas lire vos e-mails ni vos discussions dans « Messages ».
    }
    .help = Relancez l’installation de « { -browser-and-computer-use } ». Cela remet en place le composant manquant.
mail_text_may_be_left = { $computer ->
        [here] Le texte d’un e-mail est peut-être resté dans Mail sur cet ordinateur, comme signature « Alfonso temporary text ».
        [unnamed] Le texte d’un e-mail est peut-être resté dans Mail sur l’ordinateur, comme signature « Alfonso temporary text ».
       *[other] Le texte d’un e-mail est peut-être resté dans Mail sur { $computer }, comme signature « Alfonso temporary text ».
    }
    .help = { $computer ->
        [here] Ouvrez Mail sur cet ordinateur, et Alfonso retirera la signature s’il est autorisé à contrôler Mail. Sinon, supprimez-la dans les réglages de Mail.
        [unnamed] Ouvrez Mail sur l’ordinateur, et Alfonso retirera la signature s’il est autorisé à contrôler Mail. Sinon, supprimez-la dans les réglages de Mail.
       *[other] Ouvrez Mail sur { $computer }, et Alfonso retirera la signature s’il est autorisé à contrôler Mail. Sinon, supprimez-la dans les réglages de Mail.
    }
chrome_folder_open = { $computer ->
        [here] D’autres programmes de cet ordinateur peuvent modifier le Chrome que vos Fonsos utilisent. Alfonso ne vérifie que le fichier principal de Chrome, donc il ne remarquerait pas toutes les modifications.
        [unnamed] D’autres programmes de l’ordinateur peuvent modifier le Chrome que vos Fonsos utilisent. Alfonso ne vérifie que le fichier principal de Chrome, donc il ne remarquerait pas toutes les modifications.
       *[other] D’autres programmes de { $computer } peuvent modifier le Chrome que vos Fonsos utilisent. Alfonso ne vérifie que le fichier principal de Chrome, donc il ne remarquerait pas toutes les modifications.
    }
    .help = Installez Chrome pour tous les utilisateurs de l’ordinateur. Cette installation sera alors protégée contre ces modifications.
chrome_folder_not_checked = { $computer ->
        [here] Il n’a pas été possible de vérifier si d’autres programmes de cet ordinateur peuvent modifier le Chrome que vos Fonsos utilisent. Cela ne veut pas dire qu’il y a un problème.
        [unnamed] Il n’a pas été possible de vérifier si d’autres programmes de l’ordinateur peuvent modifier le Chrome que vos Fonsos utilisent. Cela ne veut pas dire qu’il y a un problème.
       *[other] Il n’a pas été possible de vérifier si d’autres programmes de { $computer } peuvent modifier le Chrome que vos Fonsos utilisent. Cela ne veut pas dire qu’il y a un problème.
    }
chrome_for_everyone_not_used = { $computer ->
        [here] Il y a sur cet ordinateur un Chrome protégé contre les modifications, mais vos Fonsos en utilisent un autre.
        [unnamed] Il y a sur l’ordinateur un Chrome protégé contre les modifications, mais vos Fonsos en utilisent un autre.
       *[other] Il y a sur { $computer } un Chrome protégé contre les modifications, mais vos Fonsos en utilisent un autre.
    }
    .help = Choisissez le Chrome installé pour tous les utilisateurs.
fonso_chrome_left_open = { $computer ->
        [here] Une fenêtre Chrome ouverte pour un Fonso est peut-être restée ouverte sur cet ordinateur.
        [unnamed] Une fenêtre Chrome ouverte pour un Fonso est peut-être restée ouverte sur l’ordinateur.
       *[other] Une fenêtre Chrome ouverte pour un Fonso est peut-être restée ouverte sur { $computer }.
    }
    .help = Elle ne contient ni vos favoris ni vos sessions. Fermez-la ou redémarrez « { -browser-and-computer-use } ».
fonso_chrome_not_checked = { $computer ->
        [here] Il n’a pas été possible de savoir si une fenêtre Chrome ouverte pour un Fonso sur cet ordinateur est encore utilisée. Cela ne veut pas dire qu’il y a un problème.
        [unnamed] Il n’a pas été possible de savoir si une fenêtre Chrome ouverte pour un Fonso sur l’ordinateur est encore utilisée. Cela ne veut pas dire qu’il y a un problème.
       *[other] Il n’a pas été possible de savoir si une fenêtre Chrome ouverte pour un Fonso sur { $computer } est encore utilisée. Cela ne veut pas dire qu’il y a un problème.
    }
    .help = Si cela continue, redémarrez « { -browser-and-computer-use } ».

a_browser_on_this_computer = Un navigateur sur cet ordinateur.
ability_all_chats = { $ability } : Toutes les discussions
ability_with_count = { $ability } : { $noun ->
    [noun_app] { $count ->
        [one] { $count } application
        [many] { $count } d’applications
       *[other] { $count } applications
    }
    [noun_calendar] { $count ->
        [one] { $count } calendrier
        [many] { $count } de calendriers
       *[other] { $count } calendriers
    }
    [noun_chat] { $count ->
        [one] { $count } discussion
        [many] { $count } de discussions
       *[other] { $count } discussions
    }
    [noun_command] { $count ->
        [one] { $count } commande
        [many] { $count } de commandes
       *[other] { $count } commandes
    }
    [noun_contact_group] { $count ->
        [one] { $count } liste de contacts
        [many] { $count } de listes de contacts
       *[other] { $count } listes de contacts
    }
    [noun_mail_command] { $count ->
        [one] { $count } commande d’e-mail
        [many] { $count } de commandes d’e-mail
       *[other] { $count } commandes d’e-mail
    }
    [noun_mailbox] { $count ->
        [one] { $count } boîte mail
        [many] { $count } de boîtes mail
       *[other] { $count } boîtes mail
    }
    [noun_note_folder] { $count ->
        [one] { $count } dossier de notes
        [many] { $count } de dossiers de notes
       *[other] { $count } dossiers de notes
    }
    [noun_reminder_list] { $count ->
        [one] { $count } liste de rappels
        [many] { $count } de listes de rappels
       *[other] { $count } listes de rappels
    }
   *[noun_site] { $count ->
        [one] { $count } site web
        [many] { $count } de sites web
       *[other] { $count } sites web
    }
 }
ability_with_two_counts = { $ability } : { $noun ->
    [noun_app] { $count ->
        [one] { $count } application
        [many] { $count } d’applications
       *[other] { $count } applications
    }
    [noun_calendar] { $count ->
        [one] { $count } calendrier
        [many] { $count } de calendriers
       *[other] { $count } calendriers
    }
    [noun_chat] { $count ->
        [one] { $count } discussion
        [many] { $count } de discussions
       *[other] { $count } discussions
    }
    [noun_command] { $count ->
        [one] { $count } commande
        [many] { $count } de commandes
       *[other] { $count } commandes
    }
    [noun_contact_group] { $count ->
        [one] { $count } liste de contacts
        [many] { $count } de listes de contacts
       *[other] { $count } listes de contacts
    }
    [noun_mail_command] { $count ->
        [one] { $count } commande d’e-mail
        [many] { $count } de commandes d’e-mail
       *[other] { $count } commandes d’e-mail
    }
    [noun_mailbox] { $count ->
        [one] { $count } boîte mail
        [many] { $count } de boîtes mail
       *[other] { $count } boîtes mail
    }
    [noun_note_folder] { $count ->
        [one] { $count } dossier de notes
        [many] { $count } de dossiers de notes
       *[other] { $count } dossiers de notes
    }
    [noun_reminder_list] { $count ->
        [one] { $count } liste de rappels
        [many] { $count } de listes de rappels
       *[other] { $count } listes de rappels
    }
   *[noun_site] { $count ->
        [one] { $count } site web
        [many] { $count } de sites web
       *[other] { $count } sites web
    }
 } et { $second_noun ->
    [noun_app] { $second_count ->
        [one] { $second_count } application
        [many] { $second_count } d’applications
       *[other] { $second_count } applications
    }
    [noun_calendar] { $second_count ->
        [one] { $second_count } calendrier
        [many] { $second_count } de calendriers
       *[other] { $second_count } calendriers
    }
    [noun_chat] { $second_count ->
        [one] { $second_count } discussion
        [many] { $second_count } de discussions
       *[other] { $second_count } discussions
    }
    [noun_command] { $second_count ->
        [one] { $second_count } commande
        [many] { $second_count } de commandes
       *[other] { $second_count } commandes
    }
    [noun_contact_group] { $second_count ->
        [one] { $second_count } liste de contacts
        [many] { $second_count } de listes de contacts
       *[other] { $second_count } listes de contacts
    }
    [noun_mail_command] { $second_count ->
        [one] { $second_count } commande d’e-mail
        [many] { $second_count } de commandes d’e-mail
       *[other] { $second_count } commandes d’e-mail
    }
    [noun_mailbox] { $second_count ->
        [one] { $second_count } boîte mail
        [many] { $second_count } de boîtes mail
       *[other] { $second_count } boîtes mail
    }
    [noun_note_folder] { $second_count ->
        [one] { $second_count } dossier de notes
        [many] { $second_count } de dossiers de notes
       *[other] { $second_count } dossiers de notes
    }
    [noun_reminder_list] { $second_count ->
        [one] { $second_count } liste de rappels
        [many] { $second_count } de listes de rappels
       *[other] { $second_count } listes de rappels
    }
   *[noun_site] { $second_count ->
        [one] { $second_count } site web
        [many] { $second_count } de sites web
       *[other] { $second_count } sites web
    }
 }
access_on_listed_sites = { $access ->
    [browse] Naviguer sur les sites web indiqués sur cette carte
    [edit] Modifier sur les sites web indiqués sur cette carte
   *[full] Accès complet au site sur les sites web indiqués sur cette carte
 }
access_on_public_sites = { $access ->
    [browse] Naviguer sur tous les sites web publics
    [edit] Modifier sur tous les sites web publics
   *[full] Accès complet au site sur tous les sites web publics
 }
accessibility = Accessibilité
account = Compte
account_without_junk = { $account ->
    [missing] { $number ->
        [missing] { $address ->
            [missing] Autre compte · toutes les boîtes mail sauf Indésirables, Spam et Corbeille
           *[other] Autre compte ({ $address }) · toutes les boîtes mail sauf Indésirables, Spam et Corbeille
        }
       *[other] { $address ->
            [missing] Autre compte { $number } · toutes les boîtes mail sauf Indésirables, Spam et Corbeille
           *[other] Autre compte { $number } ({ $address }) · toutes les boîtes mail sauf Indésirables, Spam et Corbeille
        }
    }
   *[other] { $address ->
        [missing] { $account } · toutes les boîtes mail sauf Indésirables, Spam et Corbeille
       *[other] { $account } ({ $address }) · toutes les boîtes mail sauf Indésirables, Spam et Corbeille
    }
 }
added_as_a_list_item = Ajouté comme élément de liste.
added_as_an_unticked_item = Ajouté comme élément non coché.
all_chats = Toutes les discussions
all_public_websites_in_browser = { $browser ->
    [own] Tous les sites web publics, dans le navigateur du Fonso.
   *[yours] Tous les sites web publics, dans votre Chrome.
 }
all_public_websites_permission = Tous les sites web publics : { $access ->
    [browse] Naviguer
    [edit] Modifier
    [full] Accès complet au site
    [read_only] Lecture seule
    [read] Lire
    [read_and_click] Lire et utiliser les liens et boutons ordinaires
    [read_and_type] Lire, saisir du texte et modifier des champs de formulaire
   *[read_and_change] Lire, remplir des formulaires et apporter des modifications durables
 }
allow = Autoriser
allow_ability = Autoriser la capacité « { $ability } » ?
allow_access_in_your_chrome = Autoriser l’accès dans votre Chrome ?
allow_app_control = Autoriser le contrôle d’une application ?
allow_browser_access = Autoriser l’accès dans le navigateur du Fonso ?
allow_in_app_for_a_while = { $app ->
    [missing] Autoriser pendant { $time } : utiliser votre souris dans une application sans nom lisible
   *[other] Autoriser pendant { $time } : utiliser votre souris dans { $app }
 }
allow_mouse_and_keyboard = Autoriser le contrôle de la souris et du clavier ?
allow_mouse_in_app = { $app ->
    [missing] Autoriser pendant { $time } le contrôle de la souris dans une application sans nom lisible ?
   *[other] Autoriser pendant { $time } le contrôle de la souris dans { $app } ?
 }
allow_on_listed_sites_for_a_while = Autoriser pendant { $time } au maximum sur les sites web indiqués ci-dessous
allow_on_public_sites_for_a_while = Autoriser sur tous les sites web publics pendant { $time } au maximum
allow_on_sites_for_a_while = Autoriser pendant { $time } au maximum sur ces sites uniquement (sans les sous-domaines) : { $sites }
allow_once = Autoriser une fois
allow_this_call_once = Autoriser une fois, uniquement pour cette action
allow_this_takeover_once = Autoriser une fois le contrôle de votre souris et de votre clavier, uniquement pour cette action
allow_until_app_closes = Autoriser jusqu’à la fermeture de l’application
always_allow_app = { $app ->
    [missing] Toujours autoriser : une application sans nom lisible
   *[other] Toujours autoriser : { $app }
 }
always_allow_change = { $change ->
    [reminders_complete] Toujours autoriser ce Fonso à marquer comme terminés les rappels de cette liste
    [reminders_reopen] Toujours autoriser ce Fonso à marquer comme non terminés les rappels de cette liste
    [reminders_create] Toujours autoriser ce Fonso à créer des rappels dans cette liste
    [reminders_edit] Toujours autoriser ce Fonso à modifier les rappels de cette liste
    [events_create] Toujours autoriser ce Fonso à créer des événements dans ce calendrier
    [events_edit] Toujours autoriser ce Fonso à modifier les événements de ce calendrier
    [contacts_create] Toujours autoriser ce Fonso à créer des contacts dans le compte ou la liste de contacts qui figure sur cette carte
    [contacts_edit] Toujours autoriser ce Fonso à modifier des contacts dans le compte ou la liste de contacts qui figure sur cette carte
    [notes_create] Toujours autoriser ce Fonso à créer des notes dans ce dossier
    [notes_append] Toujours autoriser ce Fonso à ajouter du texte aux notes de ce dossier
   *[notes_edit] Toujours autoriser ce Fonso à remplacer du texte dans les notes de ce dossier
 }
always_allow_change_note = { $change ->
    [reminders_complete] « Toujours autoriser » approuve aussi cette modification. Par la suite, ce Fonso pourra marquer comme terminés les rappels de cette liste sans vous demander votre accord, jusqu’à ce que vous révoquiez cette autorisation dans « Autorisations ».
    [reminders_reopen] « Toujours autoriser » approuve aussi cette modification. Par la suite, ce Fonso pourra marquer comme non terminés les rappels de cette liste sans vous demander votre accord, jusqu’à ce que vous révoquiez cette autorisation dans « Autorisations ».
    [reminders_create] « Toujours autoriser » approuve aussi cette modification. Par la suite, ce Fonso pourra créer des rappels dans cette liste sans vous demander votre accord, jusqu’à ce que vous révoquiez cette autorisation dans « Autorisations ».
    [reminders_edit] « Toujours autoriser » approuve aussi cette modification. Par la suite, ce Fonso pourra modifier les rappels de cette liste sans vous demander votre accord, jusqu’à ce que vous révoquiez cette autorisation dans « Autorisations ».
    [events_create] « Toujours autoriser » approuve aussi cette modification. Par la suite, ce Fonso pourra créer des événements dans ce calendrier sans vous demander votre accord, jusqu’à ce que vous révoquiez cette autorisation dans « Autorisations ».
    [events_edit] « Toujours autoriser » approuve aussi cette modification. Par la suite, ce Fonso pourra modifier les événements de ce calendrier sans vous demander votre accord, jusqu’à ce que vous révoquiez cette autorisation dans « Autorisations ».
    [contacts_create] « Toujours autoriser » approuve aussi cette modification. Par la suite, ce Fonso pourra créer des contacts dans le compte ou la liste de contacts qui figure sur cette carte sans vous demander votre accord, jusqu’à ce que vous révoquiez cette autorisation dans « Autorisations ».
    [contacts_edit] « Toujours autoriser » approuve aussi cette modification. Par la suite, ce Fonso pourra modifier des contacts dans le compte ou la liste de contacts qui figure sur cette carte sans vous demander votre accord, jusqu’à ce que vous révoquiez cette autorisation dans « Autorisations ».
    [notes_create] « Toujours autoriser » approuve aussi cette modification. Par la suite, ce Fonso pourra créer des notes dans ce dossier sans vous demander votre accord, jusqu’à ce que vous révoquiez cette autorisation dans « Autorisations ».
    [notes_append] « Toujours autoriser » approuve aussi cette modification. Par la suite, ce Fonso pourra ajouter du texte aux notes de ce dossier sans vous demander votre accord, jusqu’à ce que vous révoquiez cette autorisation dans « Autorisations ».
   *[notes_edit] « Toujours autoriser » approuve aussi cette modification. Par la suite, ce Fonso pourra remplacer du texte dans les notes de ce dossier sans vous demander votre accord, jusqu’à ce que vous révoquiez cette autorisation dans « Autorisations ».
 }
always_allow_computer = Toujours autoriser tout l’ordinateur, sauf les terminaux
always_allow_emails_to = { $where ->
    [this_computer] { $fonso ->
        [missing] Envoyer et toujours autoriser ce Fonso à envoyer des e-mails à { $address }, uniquement sur cet ordinateur
       *[other] Envoyer et toujours autoriser { $fonso } à envoyer des e-mails à { $address }, uniquement sur cet ordinateur
    }
   *[unsaid] { $fonso ->
        [missing] Envoyer et toujours autoriser ce Fonso à envoyer des e-mails à { $address }
       *[other] Envoyer et toujours autoriser { $fonso } à envoyer des e-mails à { $address }
    }
 }
always_allow_on_listed_sites = { $where ->
    [this_computer] Toujours autoriser (uniquement sur cet ordinateur) sur les sites web indiqués ci-dessous
   *[unsaid] Toujours autoriser sur les sites web indiqués ci-dessous
 }
always_allow_on_public_sites = { $where ->
    [this_computer] Toujours autoriser sur tous les sites web publics (uniquement sur cet ordinateur)
   *[unsaid] Toujours autoriser sur tous les sites web publics
 }
always_allow_on_sites = { $where ->
    [this_computer] { $domains ->
        [missing] { $sites ->
            [missing] Toujours autoriser (uniquement sur cet ordinateur) sur ces sites web
           *[other] Toujours autoriser (uniquement sur cet ordinateur) sur ces sites uniquement (sans les sous-domaines) : { $sites }
        }
       *[other] { $sites ->
            [missing] Toujours autoriser (uniquement sur cet ordinateur) sur ces sites (avec tous les sous-domaines) : { $domains }
           *[other] Toujours autoriser (uniquement sur cet ordinateur) sur ces sites (avec tous les sous-domaines) : { $domains } ; sur ces sites uniquement (sans les sous-domaines) : { $sites }
        }
    }
   *[unsaid] { $domains ->
        [missing] { $sites ->
            [missing] Toujours autoriser sur ces sites web
           *[other] Toujours autoriser sur ces sites uniquement (sans les sous-domaines) : { $sites }
        }
       *[other] { $sites ->
            [missing] Toujours autoriser sur ces sites (avec tous les sous-domaines) : { $domains }
           *[other] Toujours autoriser sur ces sites (avec tous les sous-domaines) : { $domains } ; sur ces sites uniquement (sans les sous-domaines) : { $sites }
        }
    }
 }
an_app_without_a_readable_name = Une application sans nom lisible
another_account = { $number ->
    [missing] Autre compte
   *[other] Autre compte { $number }
 }
app = Application
app_by_identifier = L’application { $app }
application_changed = Cette application a changé
apps_it_may_use = Applications qui peuvent être utilisées
ask_for_app = { $app ->
    [missing] Autoriser l’accès à une application sans nom lisible ?
   *[other] Autoriser l’accès à { $app } ?
 }
ask_for_more_website_access = { $browser ->
    [own] Navigateur propre au Fonso
   *[yours] Votre Chrome
 } : { $access ->
    [edit] { $public ->
        [none] étendre l’accès au niveau « Modifier » ?
        [browse] étendre l’accès au niveau « Modifier » sur les sites web indiqués sur cette carte, ou autoriser « Naviguer » sur tous les sites web publics ?
       *[edit] étendre l’accès au niveau « Modifier » sur les sites web indiqués sur cette carte, ou autoriser « Modifier » sur tous les sites web publics ?
     }
   *[full] { $public ->
        [none] passer à « Accès complet au site », y compris les formulaires de connexion et de paiement ?
        [browse] passer à « Accès complet au site » sur les sites web indiqués sur cette carte, y compris les formulaires de connexion et de paiement, ou autoriser « Naviguer » sur tous les sites web publics ?
       *[edit] passer à « Accès complet au site » sur les sites web indiqués sur cette carte, y compris les formulaires de connexion et de paiement, ou autoriser « Modifier » sur tous les sites web publics ?
     }
 }
ask_for_mouse_and_keyboard = Autoriser le contrôle de votre souris et de votre clavier ?
ask_for_mouse_in_app = { $app ->
    [missing] Autoriser pendant { $time } l’utilisation de votre souris dans une application sans nom lisible ?
   *[other] Autoriser pendant { $time } l’utilisation de votre souris dans { $app } ?
 }
ask_for_website_access = { $browser ->
    [own] Navigateur propre au Fonso
   *[yours] Votre Chrome
 } : { $access ->
    [browse] { $public ->
        [none] autoriser « Naviguer » ?
        [browse] autoriser « Naviguer » sur les sites web indiqués sur cette carte, ou « Naviguer » sur tous les sites web publics ?
       *[edit] autoriser « Naviguer » sur les sites web indiqués sur cette carte, ou « Modifier » sur tous les sites web publics ?
     }
    [edit] { $public ->
        [none] autoriser « Modifier » ?
        [browse] autoriser « Modifier » sur les sites web indiqués sur cette carte, ou « Naviguer » sur tous les sites web publics ?
       *[edit] autoriser « Modifier » sur les sites web indiqués sur cette carte, ou « Modifier » sur tous les sites web publics ?
     }
   *[full] { $public ->
        [none] autoriser « Accès complet au site », y compris les formulaires de connexion et de paiement ?
        [browse] autoriser « Accès complet au site » sur les sites web indiqués sur cette carte, y compris les formulaires de connexion et de paiement, ou « Naviguer » sur tous les sites web publics ?
       *[edit] autoriser « Accès complet au site » sur les sites web indiqués sur cette carte, y compris les formulaires de connexion et de paiement, ou « Modifier » sur tous les sites web publics ?
     }
 }
ask_to_change_item = { $change ->
    [reminders_complete] Marquer ce rappel comme terminé ?
    [reminders_reopen] Marquer ce rappel comme non terminé ?
    [reminders_create] Créer ce rappel ?
    [reminders_edit] Modifier ce rappel ?
    [events_create] Créer cet événement ?
    [events_edit] Modifier cet événement ?
    [contacts_create] Créer ce contact ?
    [contacts_edit] Modifier ce contact ?
    [notes_create] Créer cette note ?
    [notes_append] Ajouter ce texte à la note ?
    [notes_edit] Remplacer ce texte dans la note ?
    [reminders_delete] Supprimer ce rappel ?
    [events_delete] Supprimer cet événement ?
    [contacts_delete] Supprimer ce contact ?
   *[notes_delete] Supprimer cette note ?
 }
ask_to_clear_the_record = Oublier le dernier navigateur du Fonso pour qu’un nouveau puisse s’ouvrir ?
ask_to_copy_login = Copier votre session sur { $site } dans le navigateur du Fonso ?
ask_to_save_login = Enregistrer votre session sur { $site } dans « { -credential-vault } » ?
ask_to_send_this_email = Envoyer cet e-mail avec Apple Mail ?
ask_to_send_this_reply = Envoyer cette réponse avec Apple Mail ?
ask_to_use_profiles_here = Utiliser les profils du navigateur des Fonsos à leur nouvel emplacement ?
before_clearing = Avant cela
block_email = Bloquer l’envoi d’e-mails
block_email_anywhere = Bloquer l’envoi d’e-mails avec Apple Mail depuis n’importe quel compte
block_email_anywhere_to = Bloquer l’envoi d’e-mails avec Apple Mail depuis n’importe quel compte à { $to }
block_email_anywhere_to_anyone = Bloquer l’envoi d’e-mails avec Apple Mail depuis n’importe quel compte à tout destinataire
block_email_anywhere_to_domain = Bloquer l’envoi d’e-mails avec Apple Mail depuis n’importe quel compte à tout destinataire du domaine { $domain }
block_email_from_this_account = Bloquer l’envoi d’e-mails depuis ce compte
browser = Navigateur
browser_checks = { $programs ->
    [none_uses_it] Aucun programme en cours n’utilise le profil du navigateur du Fonso.
    [one_uses_it] Un programme en cours utilise le profil du navigateur du Fonso.
   *[not_all_checked] Les programmes en cours n’ont pas tous pu être vérifiés.
 } { $lock ->
    [gone] Le fichier de verrouillage du navigateur n’existe plus.
    [closed_program] Le fichier de verrouillage du navigateur désigne un programme déjà fermé.
    [other_program] Le fichier de verrouillage du navigateur désigne un programme qui n’est pas un navigateur.
    [running_browser] Le fichier de verrouillage du navigateur désigne un navigateur en cours d’utilisation.
    [other_computer] Le fichier de verrouillage du navigateur a été créé sur un autre ordinateur.
   *[unreadable] Le fichier de verrouillage du navigateur n’a pas pu être lu.
 }
browser_launched = Ouverture du navigateur
browser_profiles_moved = Les profils du navigateur ont été déplacés
browser_state = { $state ->
    [available] session disponible
    [other_keychain] copie impossible (autre trousseau)
    [temporary] seule une session temporaire est enregistrée
    [nothing_saved] rien d’enregistré
    [protected_by_system] Le système d’exploitation protège les données de ce navigateur
    [unreadable] sessions enregistrées illisibles
    [safari] copie impossible depuis Safari
   *[not_copyable] copie impossible
 }
calendars_it_may_read = Calendriers qui peuvent être lus
can_read = Peut lire.
can_read_and_act = Peut lire, appuyer sur des boutons, remplir des champs et saisir du texte.
change = Modification
change_cannot_be_undone = { $item ->
    [reminder] Le rappel contient peut-être des informations qui ne sont pas affichées ici. La suppression ne peut pas être annulée dans Alfonso.
    [event] L’événement contient peut-être des informations qui ne sont pas affichées ici. La suppression ne peut pas être annulée dans Alfonso.
    [contact] Le contact contient peut-être des informations qui ne sont pas affichées ici. La suppression ne peut pas être annulée dans Alfonso.
   *[note] La note contient peut-être des informations qui ne sont pas affichées ici. La suppression ne peut pas être annulée dans Alfonso.
 }
change_item = { $change ->
    [reminders_complete] Marquer un rappel comme terminé
    [reminders_reopen] Marquer un rappel comme non terminé
    [reminders_create] Créer un rappel
    [reminders_edit] Modifier un rappel
    [events_create] Créer un événement
    [events_edit] Modifier un événement
    [contacts_create] Créer un contact
    [contacts_edit] Modifier un contact
    [notes_create] Créer une note
    [notes_append] Ajouter du texte à une note
    [notes_edit] Remplacer du texte dans une note
    [reminders_delete] Supprimer un rappel
    [events_delete] Supprimer un événement
    [contacts_delete] Supprimer un contact
   *[notes_delete] Supprimer une note
 }
change_permission = { $change ->
    [reminders_complete] Marquer des rappels comme terminés
    [reminders_reopen] Marquer des rappels comme non terminés
    [reminders_create] Créer des rappels
    [reminders_edit] Modifier des rappels
    [events_create] Créer des événements
    [events_edit] Modifier des événements
    [contacts_create] Créer des contacts
    [contacts_edit] Modifier des contacts
    [notes_create] Créer des notes
    [notes_append] Ajouter du texte à des notes
    [notes_edit] Remplacer du texte dans des notes
    [reminders_delete] Supprimer des rappels
    [events_delete] Supprimer des événements
   *[contacts_delete] Supprimer des contacts
 }
change_permission_place = { $kind ->
    [list] { $place ->
        [missing] { $account ->
            [missing] La liste sans nom
           *[other] La liste sans nom ({ $account })
        }
       *[other] { $account ->
            [missing] La liste « { $place } »
           *[other] La liste « { $place } » ({ $account })
        }
    }
    [calendar] { $place ->
        [missing] { $account ->
            [missing] Le calendrier sans nom
           *[other] Le calendrier sans nom ({ $account })
        }
       *[other] { $account ->
            [missing] Le calendrier « { $place } »
           *[other] Le calendrier « { $place } » ({ $account })
        }
    }
    [contacts] { $place ->
        [missing] { $account ->
            [missing] Les contacts d’un compte ou d’une liste sans nom
           *[other] Les contacts d’un compte ou d’une liste sans nom ({ $account })
        }
       *[other] { $account ->
            [missing] Les contacts dans « { $place } »
           *[other] Les contacts dans « { $place } » ({ $account })
        }
    }
   *[folder] { $place ->
        [missing] { $account ->
            [missing] Le dossier sans nom
           *[other] Le dossier sans nom ({ $account })
        }
       *[other] { $account ->
            [missing] Le dossier « { $place } »
           *[other] Le dossier « { $place } » ({ $account })
        }
    }
 }
chats_it_may_read = Discussions qui peuvent être lues
checked = Résultat de la vérification
checks_run_again = Tout cela est vérifié une nouvelle fois.
choose_people_in_abilities = Pour choisir plutôt des personnes précises, activez « { $ability } » dans « Capacités ».
chosen_mail_accounts_also_allow_writing = Votre Fonso peut aussi écrire des e-mails en votre nom depuis chaque compte que vous choisissez.
clear_it = Oublier
commands = Commandes
contact_groups_it_may_read = Listes de contacts qui peuvent être lues
contact_leaves_every_group = La suppression retire le contact du compte où il est enregistré et de toutes les listes de contacts auxquelles il appartient, pas seulement du compte ou de la liste qui figure sur cette carte.
copy_a_login = Copier une session
copy_login_from = Copier ma session depuis { $browser }
covers = S’applique à
covers_every_app = S’applique à toutes les applications et permet aussi de prendre le contrôle de votre souris et de votre clavier.
covers_every_app_but_terminals = S’applique à toutes les applications sauf les terminaux et permet aussi de prendre le contrôle de votre souris et de votre clavier.
create_draft_in_mail = Créer des brouillons d’e-mails dans Mail
decline = Refuser
different_apps_run_in_it = Différentes applications peuvent s’exécuter dans ce programme. Votre accord vaut pour chacune d’elles.
domains_are = Sites web avec tous les sous-domaines : { $domains }
dont_allow = Ne pas autoriser
dont_reply = Ne pas envoyer la réponse
dont_send = Ne pas envoyer
email = E-mail
email_already_answered = Cet e-mail a déjà reçu une réponse.
email_looks_automatic = Cela ressemble à un e-mail automatique. Il se peut que personne ne lise la réponse.
email_not_checked = Alfonso n’a pas pu vérifier cet e-mail. Il est peut-être falsifié ou a peut-être déjà reçu une réponse.
email_sender_not_proven = Alfonso ne peut pas savoir si cet e-mail vient vraiment de cette adresse.
ends_early_after_a_restart = Se termine plus tôt si « { -browser-and-computer-use } » redémarre.
export_photoshop_document = Exporter un document Photoshop ouvert vers Images › Alfonso
fix_the_fonso_browser = Réparer le navigateur du Fonso
from = Copié depuis
front_and_pointer_in_any_app = Mettre des applications au premier plan, y saisir du texte et déplacer votre vrai pointeur, dans n’importe quelle application à l’écran.
i_sign_in_myself = Je me connecterai moi-même
in_a_new_empty_window = { $system ->
    [windows] Vous vous connectez dans une nouvelle fenêtre de navigateur vide. Votre propre navigateur reste tel quel. Un dossier temporaire existe pendant quelques minutes pour cette connexion. Sous Windows, les programmes de sauvegarde autres que celui de Windows peuvent le copier pendant ce temps.
   *[any] Vous vous connectez dans une nouvelle fenêtre de navigateur vide. Votre propre navigateur reste tel quel.
 }
in_your_login_store = Dans « { -credential-vault } », sur cet ordinateur.
invitees_may_be_notified = Les personnes invitées recevront peut-être une notification.
keep_it_locked = Le laisser verrouillé
keeps_profiles = { $count ->
    [1] 1 profil de navigateur est conservé.
    [one] { $count } profil de navigateur est conservé.
    [many] { $count } de profils de navigateur sont conservés.
   *[other] { $count } profils de navigateur sont conservés.
 }
last_browser_not_confirmed_closed = Après un redémarrage, CortexKit n’a pas pu confirmer que le dernier navigateur du Fonso s’était fermé.
launched_at = { $at }
let_fonso_use_ability = Autoriser { $fonso } à utiliser la capacité « { $ability } » ?
limit = Portée
location = Nouvel emplacement
mail_adds_it_below = Mail l’ajoute sous la réponse.
mail_drafts_uses_readable_accounts = Votre Fonso ne peut écrire que depuis les comptes dont vous l’autorisez à lire les e-mails.
mail_it_may_read = E-mails qui peuvent être lus
mailboxes_it_may_read = Boîtes mail qui peuvent être lues
map_place_removed = Le lieu de l’événement est aussi marqué sur la carte géographique. Cette modification enlève le repère sur la carte et conserve seulement le texte du lieu, s’il y en a un.
may_sign_you_out_elsewhere = Certains sites web n’acceptent qu’une session à la fois. Si vous vous connectez ici, vous serez peut-être déconnecté de ce site web dans vos autres navigateurs.
may_submit_forms = Le Fonso peut soumettre les formulaires suivants : { WORDS($forms, -cerebellum-forms) }.
mouse_by_identifier = Utiliser votre souris dans l’application { $app }
mouse_control_in_app = { $app ->
    [missing] Contrôle de la souris dans une application sans nom lisible
   *[other] Contrôle de la souris dans { $app }
 }
mouse_in_app_covers = { $app ->
    [missing] L’utilisation de votre souris dans une application sans nom lisible pendant { $time }. Pendant ce temps, cette application peut passer au premier plan.
   *[other] L’utilisation de votre souris dans { $app } pendant { $time }. Pendant ce temps, cette application peut passer au premier plan.
 }
named_access_covers = { $access ->
    [browse] Naviguer : Lire des pages et cliquer sur des liens et des boutons ordinaires.
    [edit] Modifier : Lire des pages, cliquer sur des liens et des boutons ordinaires, saisir du texte et modifier des champs de formulaire.
   *[full] Accès complet au site : Lire, cliquer, remplir des formulaires et faire des modifications durables. Cela comprend enregistrer, envoyer et publier, ainsi qu’envoyer des formulaires de connexion, des formulaires de paiement et des formulaires que le navigateur ne peut pas vérifier entièrement.
 }
no_alert_for_due_time = Ce rappel ne vous avertira pas à l’heure prévue.
no_cookie_is_read = Le Fonso peut alors utiliser ce site comme s’il était vous. Aucun Fonso ni agent auxiliaire ne lit les cookies eux-mêmes.
not_audited = Non vérifiée par CortexKit.
note = Remarque
note_folders_it_may_read = Dossiers de notes qui peuvent être lus
notes_keeps_recently_deleted = « Notes » conserve la note dans « Suppressions récentes » pendant 30 jours au maximum.
nothing_would_be_different = { $item ->
    [reminder] Rien ne changerait dans ce rappel.
    [event] Rien ne changerait dans cet événement.
   *[contact] Rien ne changerait dans ce contact.
 }
noun_app = application
noun_calendar = calendrier
noun_chat = discussion
noun_command = commande
noun_contact_group = liste de contacts
noun_mail_command = commande
noun_mailbox = boîte mail
noun_note_folder = dossier de notes
noun_reminder_list = liste de rappels
noun_site = site web
number_of_profiles = { $count }
only_fonso_profiles = Concerne uniquement les profils du navigateur des Fonsos, pas vos propres navigateurs.
only_over_https = Uniquement par connexion chiffrée (HTTPS) sur le port standard (443).
opened_after_sign_in = Page ouverte après la connexion
organizer_turn_on_read_only = Le Fonso pourra seulement lire. Les modifications ont un réglage à part.
original_email = E-mail d’origine
other_browsers = Autres navigateurs
other_programs_can_change_it = D’autres programmes peuvent modifier les fichiers de cette application.
permission_catching_up = Cette autorisation est temporairement suspendue pendant que cet ordinateur vérifie si des changements ont eu lieu.
photoshop_commands = Commandes Photoshop
photoshop_export_location = Enregistre un document Photoshop ouvert comme image dans Images › Alfonso.
photoshop_permission_prompt = macOS demande une seule fois si « { -browser-and-computer-use } » peut contrôler Photoshop.
privacy = Confidentialité
profiles_affected = Profils concernés
public_sites_ask_again = Le Fonso a besoin d’une approbation distincte pour les actions que le navigateur reconnaît comme un enregistrement, un envoi, une publication ou l’envoi d’un formulaire.
publisher = Éditeur
publisher_and_version = { $publisher } · version { $version }
reading_and_acting_in_app = Lire et agir dans cette application.
reminder_lists_it_may_read = Listes de rappels qui peuvent être lues
reply = Envoyer la réponse
reply_to_this_email = Répondre à cet e-mail ?
save_a_login = Enregistrer une session
see_photoshop_documents = Voir les noms des documents ouverts dans Photoshop
send = Envoyer
send_email = Envoyer des e-mails
send_email_from_this_account = Envoyer des e-mails depuis ce compte
send_email_from_to = Envoyer des e-mails de { $from } à { $to }
send_email_from_to_anyone = Envoyer des e-mails de { $from } à n’importe quel destinataire
send_email_from_to_domain = Envoyer des e-mails de { $from } à n’importe quel destinataire du domaine { $domain }
send_email_in_mail = Envoyer des e-mails avec Mail
send_email_with_apple_mail = Envoyer un e-mail avec Apple Mail
shows_your_own_network = Cette page affiche aussi du contenu de votre propre réseau. Si vous autorisez l’accès, le Fonso le voit aussi.
sign_in_page = Page de connexion
signature_has_changed = La signature numérique de cette application a changé depuis que vous l’avez autorisée. Ce n’est peut-être plus l’application que vous avez autorisée.
site = Site web
site_can_save_by_itself = Un site web peut enregistrer des modifications quand le Fonso clique ou saisit du texte. Ces limites s’appliquent à ce que fait le Fonso, pas à la réaction du site web.
site_with_subdomains_in_browser = { $browser ->
    [own] { $site } avec tous les sous-domaines, dans le navigateur du Fonso.
   *[yours] { $site } avec tous les sous-domaines, dans votre Chrome.
 }
site_without_subdomains_in_browser = { $browser ->
    [own] { $site } sans les sous-domaines, dans le navigateur du Fonso.
   *[yours] { $site } sans les sous-domaines, dans votre Chrome.
 }
sites_are = Sites web sans les sous-domaines : { $sites }
sites_it_may_open = Sites web qui peuvent être ouverts
storage = Lieu d’enregistrement
subdomains_only_over_https = Pour les sites web avec sous-domaines : uniquement par connexion chiffrée (HTTPS) sur le port standard (443).
switches_accessibility_on = Cela active aussi les fonctions d’accessibilité de votre bureau. Sans elles, les Fonsos ne peuvent pas voir vos applications.
terminal_runs_commands = { $fonso ->
    [missing] Dans un terminal, ce Fonso peut exécuter n’importe quelle commande avec vos droits.
   *[other] Dans un terminal, { $fonso } peut exécuter n’importe quelle commande avec vos droits.
 }
the_ability = { $ability }
the_fonso_browser_profile = Profil du navigateur du Fonso
the_fonso_browser_profiles = Profils du navigateur des Fonsos
these_sites = { $sites }
time_not_recorded = Heure non enregistrée
to_stop = Pour arrêter
touch_mouse_or_keyboard = Bougez votre souris ou appuyez sur une touche.
unknown = information inconnue
use_app_for_a_while = { $app ->
    [missing] Autoriser pendant { $time } : une application sans nom lisible
   *[other] Autoriser pendant { $time } : { $app }
 }
use_computer_for_a_while = Autoriser tout l’ordinateur pendant { $time }
use_them_here = Les utiliser au nouvel emplacement
warning = Avertissement
website_permission = { $reach ->
    [exact] { $site }
   *[with_subdomains] { $site } avec tous les sous-domaines
 } : { $access ->
    [browse] Naviguer
    [edit] Modifier
    [full] Accès complet au site
    [read_only] Lecture seule
    [read] Lire
    [read_and_click] Lire et utiliser les liens et boutons ordinaires
    [read_and_type] Lire, saisir du texte et modifier des champs de formulaire
   *[read_and_change] Lire, remplir des formulaires et apporter des modifications durables
 }
what_access_covers = { $access ->
    [browse] Lire des pages et cliquer sur des liens et des boutons ordinaires.
    [edit] Lire des pages, cliquer sur des liens et des boutons ordinaires, saisir du texte et modifier des champs de formulaire.
   *[full] Lire, cliquer, remplir des formulaires et faire des modifications durables. Cela comprend enregistrer, envoyer et publier, ainsi qu’envoyer des formulaires de connexion, des formulaires de paiement et des formulaires que le navigateur ne peut pas vérifier entièrement.
 }
whole_computer = Tout l’ordinateur
whole_computer_with_mouse = Tout l’ordinateur, y compris votre souris et votre clavier
why = Raison
writing_in_apple_mail = Écrire dans Apple Mail
your_chrome = Votre Chrome
your_mouse_and_keyboard = Votre souris et votre clavier
your_own_chrome = Votre propre Chrome, avec vos sessions ouvertes
your_own_network = Votre propre réseau
card_site_question = { $access ->
    [browse] { $fonso ->
        [missing] Autoriser ce Fonso à naviguer sur { $sites } ?
       *[other] Autoriser { $fonso } à naviguer sur { $sites } ?
     }
    [edit] { $fonso ->
        [missing] Autoriser ce Fonso à saisir du texte sur { $sites } ?
       *[other] Autoriser { $fonso } à saisir du texte sur { $sites } ?
     }
   *[full] { $fonso ->
        [missing] Autoriser ce Fonso à tout faire sur { $sites } ?
       *[other] Autoriser { $fonso } à tout faire sur { $sites } ?
     }
 }
card_site_question_count = { $count ->
    [many] { $access ->
        [browse] { $fonso ->
            [missing] Autoriser ce Fonso à naviguer sur ces { $count } de sites web ?
           *[other] Autoriser { $fonso } à naviguer sur ces { $count } de sites web ?
         }
        [edit] { $fonso ->
            [missing] Autoriser ce Fonso à saisir du texte sur ces { $count } de sites web ?
           *[other] Autoriser { $fonso } à saisir du texte sur ces { $count } de sites web ?
         }
       *[full] { $fonso ->
            [missing] Autoriser ce Fonso à tout faire sur ces { $count } de sites web ?
           *[other] Autoriser { $fonso } à tout faire sur ces { $count } de sites web ?
         }
     }
   *[other] { $access ->
        [browse] { $fonso ->
            [missing] Autoriser ce Fonso à naviguer sur ces { $count } sites web ?
           *[other] Autoriser { $fonso } à naviguer sur ces { $count } sites web ?
         }
        [edit] { $fonso ->
            [missing] Autoriser ce Fonso à saisir du texte sur ces { $count } sites web ?
           *[other] Autoriser { $fonso } à saisir du texte sur ces { $count } sites web ?
         }
       *[full] { $fonso ->
            [missing] Autoriser ce Fonso à tout faire sur ces { $count } sites web ?
           *[other] Autoriser { $fonso } à tout faire sur ces { $count } sites web ?
         }
     }
 }
card_site_question_this = { $access ->
    [browse] { $fonso ->
        [missing] Autoriser ce Fonso à naviguer sur ce site web ?
       *[other] Autoriser { $fonso } à naviguer sur ce site web ?
     }
    [edit] { $fonso ->
        [missing] Autoriser ce Fonso à saisir du texte sur ce site web ?
       *[other] Autoriser { $fonso } à saisir du texte sur ce site web ?
     }
   *[full] { $fonso ->
        [missing] Autoriser ce Fonso à tout faire sur ce site web ?
       *[other] Autoriser { $fonso } à tout faire sur ce site web ?
     }
 }
card_sites = Sites web
card_site_own_browser = Le Fonso utilise pour cela son propre navigateur.
card_site_chrome = Le Fonso utilise votre navigateur Chrome et les sessions que vous y avez ouvertes.
card_site_browse_already = Jusqu’ici, il ne pouvait qu’y naviguer.
card_site_browse = Avec votre accord, il pourra lire des pages et utiliser des liens et des boutons ordinaires.
card_site_browse_can_save = Sur certains sites web, un simple clic peut déjà enregistrer quelque chose.
card_site_edit = Avec votre accord, il pourra lire, cliquer et remplir des champs. Avant d’envoyer un formulaire, il vous demandera à nouveau votre accord, mais seulement si le navigateur le reconnaît.
card_site_edit_if_allowed = Avec votre accord, il pourra lire, cliquer et remplir des champs. Avant d’envoyer un formulaire, il vous demandera à nouveau votre accord, mais seulement si le navigateur le reconnaît.
card_site_local_network = La page affiche aussi du contenu de votre propre réseau. { $fonso ->
    [missing] Ce Fonso
   *[other] { $fonso }
 } le verrait aussi.
card_site_edit_can_save = Sur certains sites web, cliquer ou saisir du texte peut déjà enregistrer quelque chose.
card_site_full = Avec votre accord, il pourra faire tout ce que vous pouvez y faire, y compris se connecter, payer, envoyer et publier.
card_allow_for_minutes = Autoriser pendant { $time }
card_allow_always = { $where ->
    [this_computer] Toujours autoriser (uniquement sur cet ordinateur)
   *[unsaid] Toujours autoriser
 }
card_site_subdomains = { $sites ->
    [one] Également sur tous les sous-domaines de ce site web.
   *[several] Également sur tous les sous-domaines de ces sites web.
 }
card_site_subdomains_some = { $sites ->
    [one] Également sur tous les sous-domaines de ce site web : { $sites }.
   *[other] Également sur tous les sous-domaines de ces sites web : { $sites }.
 }
card_site_subdomains_of_domains = { $domains ->
    [one] Également sur { $domains }, ainsi que sur tous ses sous-domaines.
   *[other] Également sur { $domains }, ainsi que sur tous leurs sous-domaines.
 }
card_allow_public_for_minutes = Autoriser sur tous les sites web publics pendant { $time }
card_allow_public_always = { $where ->
    [this_computer] Toujours autoriser sur tous les sites web publics (uniquement sur cet ordinateur)
   *[unsaid] Toujours autoriser sur tous les sites web publics
 }
card_site_public_type_not_send = Là, le Fonso peut saisir du texte, mais ne peut rien envoyer.
card_site_public_chat_exception = Dans Slack, Discord et Telegram, le Fonso vous demande toujours votre accord avant de saisir du texte.
card_chat_write_as_you = Là, le Fonso peut écrire à n’importe qui en votre nom, y compris à vos autres Fonsos.
card_app_question = { $app ->
    [missing] { $fonso ->
        [missing] Autoriser ce Fonso à utiliser une application sans nom lisible ?
       *[other] Autoriser { $fonso } à utiliser une application sans nom lisible ?
     }
   *[other] { $fonso ->
        [missing] Autoriser ce Fonso à utiliser l’application { $app } ?
       *[other] Autoriser { $fonso } à utiliser l’application { $app } ?
     }
 }
card_app_signature_changed = La signature numérique de cette application a changé depuis que vous l’avez autorisée. Ce n’est peut-être plus la même application.
card_app_access = Le Fonso peut lire ce que cette application affiche et s’en servir.
card_app_access_named = { $fonso ->
    [missing] Ce Fonso
   *[other] { $fonso }
 } peut lire ce que cette application affiche et s’en servir.
card_terminal_access = Dans un terminal, le Fonso peut exécuter n’importe quelle commande avec vos droits.
card_app_files_can_change = D’autres programmes peuvent modifier les fichiers de cette application. Votre autorisation prend donc fin dès que l’application se ferme.
card_shared_runtime = { $app ->
    [missing] Différentes applications peuvent s’exécuter dans cette application. Votre accord vaut pour toutes.
   *[other] Différentes applications peuvent s’exécuter dans { $app }. Votre accord vaut pour toutes.
 }
card_allow_once = Autoriser une fois
card_allow_until_closed = Autoriser jusqu’à la fermeture de l’application
card_mouse_keyboard_question = { $fonso ->
    [missing] Autoriser ce Fonso à utiliser votre souris et votre clavier ?
   *[other] Autoriser { $fonso } à utiliser votre souris et votre clavier ?
 }
card_mouse_keyboard_access = Le Fonso peut mettre n’importe quelle application au premier plan, saisir du texte et déplacer votre pointeur.
card_mouse_app_question = { $app ->
    [missing] { $fonso ->
        [missing] Autoriser ce Fonso à utiliser votre souris dans une application sans nom lisible pendant { $time } ?
       *[other] Autoriser { $fonso } à utiliser votre souris dans une application sans nom lisible pendant { $time } ?
     }
   *[other] { $fonso ->
        [missing] Autoriser ce Fonso à utiliser votre souris dans { $app } pendant { $time } ?
       *[other] Autoriser { $fonso } à utiliser votre souris dans { $app } pendant { $time } ?
     }
 }
card_mouse_app_front = { $app ->
    [missing] Cette application peut passer au premier plan.
   *[other] { $app } peut passer au premier plan.
 }
card_mouse_stop = Pour arrêter le Fonso, bougez la souris ou appuyez sur une touche.
card_computer_for_minutes = Autoriser l’accès à tout l’ordinateur pendant { $time }
card_computer_for_minutes_detail = Le Fonso peut utiliser toutes les applications, ainsi que votre souris et votre clavier.
card_computer_always = Toujours autoriser l’accès à tout l’ordinateur, sauf les terminaux
card_computer_always_detail = Le Fonso peut utiliser toutes les autres applications, ainsi que votre souris et votre clavier.
card_computer_always_with_exceptions = Toujours autoriser l’accès à tout l’ordinateur, avec des exceptions
card_computer_always_exceptions_detail = Le Fonso peut utiliser toutes les applications, ainsi que votre souris et votre clavier. Il vous demande votre accord chaque fois qu’il s’apprête à utiliser un terminal, Slack, Discord ou Telegram.
card_login_capture_question = Enregistrer votre session sur { $site } dans « { -credential-vault } » ?
card_login_new_window = Vous vous connectez vous-même dans une nouvelle fenêtre du navigateur.
card_login_may_sign_out = Certains sites web vous déconnectent ensuite de vos autres navigateurs.
card_login_windows_backup = Sous Windows, le dossier temporaire de connexion n’existe que quelques minutes. La sauvegarde de Windows l’exclut, mais un autre logiciel de sauvegarde peut le copier avec votre session pendant ce temps.
card_login_copy_question = Copier votre session sur { $site } dans le navigateur du Fonso ?
card_login_copy_access = { $fonso ->
    [missing] Ce Fonso
   *[other] { $fonso }
 } pourra alors utiliser ce site web comme si c’était vous. Le Fonso ne peut pas lire les cookies eux-mêmes.
card_browser_forget_question = Considérer le dernier navigateur du Fonso comme fermé pour pouvoir en ouvrir un nouveau ?
card_browser_forget_recheck = Après un redémarrage, CortexKit n’a pas pu confirmer que le dernier navigateur s’était fermé. Avant de le considérer comme fermé, CortexKit vérifiera à nouveau.
card_browser_started = Ouverture
card_browser_profiles_question = Utiliser les profils du navigateur des Fonsos à leur nouvel emplacement ?
card_browser_profiles_kept = { $count ->
    [1] 1 profil de navigateur est conservé.
    [one] { $count } profil de navigateur est conservé.
    [many] { $count } de profils de navigateur sont conservés.
   *[other] { $count } profils de navigateur sont conservés.
 }
