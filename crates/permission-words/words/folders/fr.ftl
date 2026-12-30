folders_approve = Approuver…

folders_approved = Approuvé

folders_cant_verify = { $computer ->
    [unnamed] Impossible de vérifier ce dossier. On ne sait donc pas s’il est approuvé sur l’ordinateur.
   *[other] Impossible de vérifier ce dossier. On ne sait donc pas s’il est approuvé sur { $computer }.
}

folders_changed = Le dossier a changé. Vérifiez-le à nouveau.

folders_checking = Vérification…

folders_checking_one = Vérification du dossier…

folders_declined = Vous ne l’avez pas approuvé.

folders_no_check = { $computer } n’a pas pu vous demander de confirmer, le dossier n’y a donc pas été approuvé.

folders_none = Aucun dossier.

folders_not_approved = { $computer ->
    [unnamed] Le dossier n’est pas approuvé sur l’ordinateur.
   *[other] Le dossier n’est pas approuvé sur { $computer }.
}

folders_not_confirmed = { $computer ->
    [unnamed] On ne sait pas si le dossier est approuvé sur l’ordinateur.
   *[other] On ne sait pas si le dossier est approuvé sur { $computer }.
}

folders_not_read = { $computer ->
    [unnamed] Impossible de lire les dossiers sur l’ordinateur.
   *[other] Impossible de lire les dossiers sur { $computer }.
}

folders_not_read_any = { $computer ->
    [unnamed] Impossible de lire les dossiers sur l’ordinateur. On ne sait donc pas lesquels sont approuvés.
   *[other] Impossible de lire les dossiers sur { $computer }. On ne sait donc pas lesquels sont approuvés.
}

folders_not_read_older = { $computer ->
    [unnamed] Impossible de lire les dossiers sur l’ordinateur. Ce qui s’affiche ici n’est donc peut-être plus à jour.
   *[other] Impossible de lire les dossiers sur { $computer }. Ce qui s’affiche ici n’est donc peut-être plus à jour.
}

folders_not_read_this = { $computer ->
    [unnamed] Impossible de lire les dossiers sur l’ordinateur. On ne sait donc pas si celui-ci est approuvé maintenant.
   *[other] Impossible de lire les dossiers sur { $computer }. On ne sait donc pas si celui-ci est approuvé maintenant.
}

folders_not_sent = { $computer ->
    [unnamed] Votre approbation n’est pas parvenue à l’ordinateur. Réessayez.
   *[other] Votre approbation n’est pas parvenue à { $computer }. Réessayez.
}

folders_not_shown = { $computer } a refusé d’afficher ses dossiers.

folders_on_computer = { $computer ->
    [unnamed] Approuvez-le sur l’ordinateur.
   *[other] Approuvez-le sur { $computer }.
}

folders_project = Dossier de projet

folders_projects = Projets

folders_reading = Lecture des dossiers…

folders_refused = { $computer } a refusé votre approbation, le dossier n’y a donc pas été approuvé.

folders_title = Approbations de dossiers

folders_too_old = { $computer } ne peut pas encore afficher ses dossiers ici. Mettez CortexKit à jour sur cet ordinateur.

folders_unreadable = { $count ->
    [one] { $computer ->
        [unnamed] { NUMBER($count) } dossier ne peut pas s’afficher ici. Regardez-le sur l’ordinateur.
       *[other] { NUMBER($count) } dossier ne peut pas s’afficher ici. Regardez-le sur { $computer }.
    }
    [many] { $computer ->
        [unnamed] { NUMBER($count) } de dossiers ne peuvent pas s’afficher ici. Regardez-les sur l’ordinateur.
       *[other] { NUMBER($count) } de dossiers ne peuvent pas s’afficher ici. Regardez-les sur { $computer }.
    }
   *[other] { $computer ->
        [unnamed] { NUMBER($count) } dossiers ne peuvent pas s’afficher ici. Regardez-les sur l’ordinateur.
       *[other] { NUMBER($count) } dossiers ne peuvent pas s’afficher ici. Regardez-les sur { $computer }.
    }
}

folders_waiting = En attente de confirmation…

folders_warning = N’approuvez que les dossiers que vous jugez sûrs. Les Fonsos peuvent lire et modifier les fichiers de chaque dossier approuvé.

folders_workspace = Dossier d’espace de travail

folders_workspaces = Espaces de travail

folders_yes = Approuver
