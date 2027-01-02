workspace = Espace de travail
change = Modifier
no_workspace = Sans espace de travail
unnamed_workspace = Espace de travail sans nom
choose = { $computer ->
    [here] { $project ->
        [unnamed] Sur cet ordinateur. Choisissez où placer ce projet.
       *[other] Sur cet ordinateur. Choisissez où placer { $project }.
    }
    [unnamed] { $project ->
        [unnamed] Sur l’ordinateur. Choisissez où placer ce projet.
       *[other] Sur l’ordinateur. Choisissez où placer { $project }.
    }
   *[other] { $project ->
        [unnamed] Sur { $computer }. Choisissez où placer ce projet.
       *[other] Sur { $computer }. Choisissez où placer { $project }.
    }
}
project_count = { $count ->
    [one] { NUMBER($count) } projet
    [many] { NUMBER($count) } de projets
   *[other] { NUMBER($count) } projets
}
known_by = { $count } : { $names }
known_by_more = { $count } : { $names }, …

title = { $project ->
    [unnamed] { $workspace ->
        [unnamed] Déplacer ce projet vers cet espace de travail ?
       *[other] Déplacer ce projet vers { $workspace } ?
    }
   *[other] { $workspace ->
        [unnamed] Déplacer { $project } vers cet espace de travail ?
       *[other] Déplacer { $project } vers { $workspace } ?
    }
}
stays = Le projet garde ses dossiers et ses propres souvenirs.
comes_along = { $count ->
    [one] { $fonsos } suit le projet, qui garde ses dossiers et ses propres souvenirs.
   *[other] { $fonsos } suivent le projet, qui garde ses dossiers et ses propres souvenirs.
}
some_come_along = { $count ->
    [one] { NUMBER($count) } Fonso suit le projet, qui garde ses dossiers et ses propres souvenirs.
    [many] { NUMBER($count) } de Fonsos suivent le projet, qui garde ses dossiers et ses propres souvenirs.
   *[other] { NUMBER($count) } Fonsos suivent le projet, qui garde ses dossiers et ses propres souvenirs.
}
shares = { $from ->
    [unnamed] { $to ->
        [unnamed] Les règles et les souvenirs communs de l’ancien espace de travail y restent. Après le déplacement, le projet utilisera les règles et les souvenirs communs du nouvel espace de travail.
       *[other] Les règles et les souvenirs communs de l’ancien espace de travail y restent. Après le déplacement, le projet utilisera les règles et les souvenirs communs de l’espace de travail { $to }.
    }
   *[other] { $to ->
        [unnamed] Les règles et les souvenirs communs de l’espace de travail { $from } y restent. Après le déplacement, le projet utilisera les règles et les souvenirs communs du nouvel espace de travail.
       *[other] Les règles et les souvenirs communs de l’espace de travail { $from } y restent. Après le déplacement, le projet utilisera les règles et les souvenirs communs de l’espace de travail { $to }.
    }
}
shares_first = { $to ->
    [unnamed] Après le déplacement, le projet utilisera les règles et les souvenirs communs du nouvel espace de travail.
   *[other] Après le déplacement, le projet utilisera les règles et les souvenirs communs de l’espace de travail { $to }.
}
ends = { $workspace ->
    [missing] { $fonso } dépend de { $supervisor }. Ce lien prend fin avec le déplacement. { $fonso } dépendra alors de vous.
   *[other] { $fonso } dépend de { $supervisor }, qui est dans l’espace de travail { $workspace }. Ce lien prend fin avec le déplacement. { $fonso } dépendra alors de vous.
}
more_end = { $count ->
    [one] { NUMBER($count) } autre Fonso dépend d’un responsable qui ne sera pas déplacé avec le projet. Ce lien prend fin lui aussi. Ce Fonso dépendra alors de vous.
    [many] { NUMBER($count) } d’autres Fonsos dépendent d’un responsable qui ne sera pas déplacé avec le projet. Ces liens prennent fin eux aussi. Ces Fonsos dépendront alors de vous.
   *[other] { NUMBER($count) } autres Fonsos dépendent d’un responsable qui ne sera pas déplacé avec le projet. Ces liens prennent fin eux aussi. Ces Fonsos dépendront alors de vous.
}
some_end = { $count ->
    [one] { NUMBER($count) } Fonso dépend d’un responsable qui ne sera pas déplacé avec le projet. Ce lien prend fin avec le déplacement. Ce Fonso dépendra alors de vous.
    [many] { NUMBER($count) } de Fonsos dépendent d’un responsable qui ne sera pas déplacé avec le projet. Ces liens prennent fin avec le déplacement. Ces Fonsos dépendront alors de vous.
   *[other] { NUMBER($count) } Fonsos dépendent d’un responsable qui ne sera pas déplacé avec le projet. Ces liens prennent fin avec le déplacement. Ces Fonsos dépendront alors de vous.
}
move_now = Déplacer
cancel = Annuler
close = Fermer
try_again = Réessayer

changed = Quelque chose a changé entre-temps. Regardez à nouveau.
unread = Impossible de voir pour le moment ce que le déplacement changerait.
cant_agree = Vos ordinateurs ne peuvent pas se mettre d’accord pour le moment. Rien n’a été déplacé. Réessayez dans un instant.
gone = Ce projet n’existe plus.
workspace_gone = Cet espace de travail n’existe plus. Choisissez-en un autre.
not_permitted = { $computer ->
    [here] Cet appareil n’est pas autorisé à déplacer des projets sur cet ordinateur.
    [unnamed] Cet appareil n’est pas autorisé à déplacer des projets sur l’ordinateur.
   *[other] Cet appareil n’est pas autorisé à déplacer des projets sur { $computer }.
}
not_moved = Le projet n’a pas pu être déplacé.
not_known = On ne sait pas encore si le projet a été déplacé.
