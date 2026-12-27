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
        [here] Les autorisations partagées entre vos ordinateurs ne s’appliquent pas sur cet ordinateur tant que toutes vos révocations ne lui sont pas parvenues. Vos Fonsos vous redemandent donc votre approbation.
        [unnamed] Les autorisations partagées entre vos ordinateurs ne s’appliquent pas sur l’ordinateur concerné tant que toutes vos révocations ne lui sont pas parvenues. Vos Fonsos vous redemandent donc votre approbation.
       *[other] Les autorisations partagées entre vos ordinateurs ne s’appliquent pas sur { $computer } tant que toutes vos révocations ne lui sont pas parvenues. Vos Fonsos vous redemandent donc votre approbation.
    }
    .help = { $computer ->
        [here] Si cela continue, vérifiez que cet ordinateur est en ligne.
        [unnamed] Si cela continue, vérifiez que l’ordinateur est en ligne.
       *[other] Si cela continue, vérifiez que { $computer } est en ligne.
    }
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
store_setup_needed = { $store ->
        [calendar] « { -browser-and-computer-use } » n’a pas encore le droit de lire vos calendriers.
        [contacts] « { -browser-and-computer-use } » n’a pas encore le droit de lire vos contacts.
        [mail] « { -browser-and-computer-use } » n’a pas encore le droit de lire vos e-mails.
        [messages] « { -browser-and-computer-use } » n’a pas encore le droit de lire vos discussions dans « Messages ».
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
            [reminders] Vos rappels ne peuvent pas être lus avec le système de cet ordinateur.
           *[other] Cela ne peut pas être lu avec le système de cet ordinateur.
        }
        [unnamed] { $store ->
            [calendar] Vos calendriers ne peuvent pas être lus avec le système de l’ordinateur.
            [contacts] Vos contacts ne peuvent pas être lus avec le système de l’ordinateur.
            [mail] Vos e-mails ne peuvent pas être lus avec le système de l’ordinateur.
            [messages] Vos discussions dans « Messages » ne peuvent pas être lues avec le système de l’ordinateur.
            [reminders] Vos rappels ne peuvent pas être lus avec le système de l’ordinateur.
           *[other] Cela ne peut pas être lu avec le système de l’ordinateur.
        }
       *[other] { $store ->
            [calendar] Vos calendriers ne peuvent pas être lus avec le système de { $computer }.
            [contacts] Vos contacts ne peuvent pas être lus avec le système de { $computer }.
            [mail] Vos e-mails ne peuvent pas être lus avec le système de { $computer }.
            [messages] Vos discussions dans « Messages » ne peuvent pas être lues avec le système de { $computer }.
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
        [reminders] Vos rappels ne peuvent pas être lus, car cette version de « { -browser-and-computer-use } » ne sait pas comment ils sont enregistrés.
       *[other] Cela ne peut pas être lu, car cette version de « { -browser-and-computer-use } » ne sait pas comment c’est enregistré.
    }
    .help = Mettez « { -browser-and-computer-use } » à jour.
store_failed = { $store ->
        [calendar] Vos calendriers ne peuvent pas être lus en ce moment.
        [contacts] Vos contacts ne peuvent pas être lus en ce moment.
        [mail] Vos e-mails ne peuvent pas être lus en ce moment.
        [messages] Vos discussions dans « Messages » ne peuvent pas être lues en ce moment.
        [reminders] Vos rappels ne peuvent pas être lus en ce moment.
       *[other] Cela ne peut pas être lu en ce moment.
    }
    .help = Réessayez dans un instant. Si cela continue, vérifiez que l’application qui contient ces données fonctionne encore.
reader_unverified = { $store ->
        [calendar] Vos calendriers ne peuvent pas être lus, car un composant de « { -browser-and-computer-use } » ne correspond pas à cette version.
        [contacts] Vos contacts ne peuvent pas être lus, car un composant de « { -browser-and-computer-use } » ne correspond pas à cette version.
        [mail] Vos e-mails ne peuvent pas être lus, car un composant de « { -browser-and-computer-use } » ne correspond pas à cette version.
        [messages] Vos discussions dans « Messages » ne peuvent pas être lues, car un composant de « { -browser-and-computer-use } » ne correspond pas à cette version.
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
