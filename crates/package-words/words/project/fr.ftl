project_ask_clear = Retirer le type de ce projet ?

project_ask_default = Utiliser le pack de mémoire par défaut ?

project_ask_pack = Utiliser ce pack de mémoire ?

project_back_none = Retirer à nouveau le type…

project_cant_check = Cette modification n’a pas pu être vérifiée.

project_cant_verify = { $computer ->
    [unnamed] L’ordinateur n’a pas pu vous demander de confirmer que c’est vous, rien n’a donc été modifié.
   *[other] { $computer } n’a pas pu vous demander de confirmer que c’est vous, rien n’a donc été modifié.
}

project_certified = Version officielle vérifiée

project_change_link = Modifier…

project_changed_there = Le projet a changé sur l’ordinateur. La page affiche son état actuel. Si vous voulez toujours effectuer cette modification, faites à nouveau votre choix.

project_checking = Vérification auprès de l’ordinateur…

project_declined = Le choix précédent reste en place. La confirmation de votre identité n’a pas abouti.

project_default_built_in = Le pack intégré par défaut

project_default_chosen = Choisi pour ce projet

project_default_kind = Le pack par défaut de ce type

project_folders = Dossiers

project_folders_not_read = Impossible de lire les dossiers.

project_folders_old = Impossible de relire les dossiers. Voici les derniers connus.

project_follow = Toujours utiliser le pack par défaut du type de projet

project_follows = Utilise le pack par défaut du type de projet

project_fonsos = Fonsos

project_fonsos_not_read = Impossible de savoir qui travaille ici.

project_fonsos_old = Impossible de vérifier à nouveau qui travaille ici. Voici la dernière liste connue.

project_gone = { $computer ->
    [unnamed] L’ordinateur n’a plus ce projet.
   *[other] { $computer } n’a plus ce projet.
}

project_head = Responsable du projet

project_in_use = Utilisé

project_kind = Type

project_kind_unread = Impossible de lire le type

project_left_behind = { $count ->
    [one] { NUMBER($count) } souvenir de ce projet appartient à une catégorie absente de ce pack. Il reste enregistré, mais ne sera pas pris en compte lors de l’entretien nocturne.
    [many] { NUMBER($count) } de souvenirs de ce projet appartiennent à des catégories absentes de ce pack. Ils restent enregistrés, mais ne seront pas pris en compte lors de l’entretien nocturne.
   *[other] { NUMBER($count) } souvenirs de ce projet appartiennent à des catégories absentes de ce pack. Ils restent enregistrés, mais ne seront pas pris en compte lors de l’entretien nocturne.
}

project_left_uncounted = Impossible pour le moment de savoir combien de souvenirs seront laissés de côté. Les souvenirs des catégories absentes de ce pack restent enregistrés, mais ne seront pas pris en compte lors de l’entretien nocturne.

project_looking = Vérification : l’ordinateur a-t-il enregistré la modification ?

project_maybe_old = Impossible de relire cette information. Elle a donc peut-être changé.

project_new_default = Les nouveaux souvenirs utiliseront le pack par défaut de ce type.

project_new_pack = Les nouveaux souvenirs utiliseront ce pack.

project_no_default = Il n’y a pas de pack par défaut pour ce projet, qui n’enregistre donc aucun nouveau souvenir.

project_no_folders = Aucun dossier pour ce projet.

project_no_folders_here = { $computer ->
    [unnamed] Aucun des dossiers de ce projet n’est sur l’ordinateur.
   *[other] Aucun des dossiers de ce projet n’est sur { $computer }.
}

project_no_fonsos = Aucun Fonso ne travaille dans ce projet.

project_no_pack = { $computer ->
    [unnamed] Ce pack n’est plus sur l’ordinateur. Installez-le sur cet ordinateur ou choisissez-en un autre.
   *[other] Ce pack n’est plus sur { $computer }. Installez-le sur cet ordinateur ou choisissez-en un autre.
}

project_no_replacement = L’ordinateur n’a pas pu indiquer quel pack ce projet utiliserait à la place.

project_none_outside = Aucun souvenir de ce projet n’appartient à une catégorie absente de ce pack.

project_not_allowed = { $computer ->
    [unnamed] { WORDS($device, -this-device-first) } ne peut pas modifier les projets sur l’ordinateur. Faites-le dans Alfonso sur cet ordinateur.
   *[other] { WORDS($device, -this-device-first) } ne peut pas modifier les projets sur { $computer }. Faites-le dans Alfonso sur cet ordinateur.
}

project_not_checked_kind = Impossible de vérifier si ce projet continuera à enregistrer des souvenirs.

project_not_for_projects = Ce paquet n’est pas un pack de mémoire pour les projets.

project_not_sent = La modification n’a pas été envoyée.

project_not_set = Non défini

project_not_trusted = { $computer ->
    [unnamed] L’ordinateur ne fait pas confiance à l’éditeur de ce pack.
   *[other] { $computer } ne fait pas confiance à l’éditeur de ce pack.
}

project_only_there = Changez le type ou le pack de mémoire dans Alfonso sur un ordinateur.

project_pack = Pack de mémoire

project_pack_not_there = { $computer ->
    [unnamed] Absent sur l’ordinateur
   *[other] Absent sur { $computer }
}

project_pack_stays = Le pack de mémoire ne change pas.

project_pack_unavailable = { $computer ->
    [unnamed] Indisponible sur l’ordinateur
   *[other] Indisponible sur { $computer }
}

project_pack_unknown = État inconnu

project_pack_unread = Impossible de lire le pack de mémoire

project_packs = Packs de mémoire

project_pick = Choisissez une option pour vérifier la modification avant de confirmer que c’est vous.

project_question_kind = Passer au type « { $kind } » ?

project_reading = Chargement…

project_reading_folders = Chargement des dossiers…

project_refused = L’ordinateur a refusé cette modification.

project_reply_lost = La réponse de l’ordinateur s’est perdue. On ne sait pas encore si la modification a été enregistrée.

project_return_to = Revenir à « { $pack } »…

project_return_to_default = Rétablir le pack par défaut de ce type…

project_return_to_kind = Revenir à « { $kind } »…

project_saved = Enregistré

project_show = Voir

project_status_checking = L’ordinateur doit encore vérifier une modification.

project_status_ended = La dernière modification demande votre attention.

project_stops_saving = Ce projet n’enregistrera plus de nouveaux souvenirs. Les souvenirs existants restent enregistrés. Choisissez un pack de mémoire ou rétablissez le type précédent pour reprendre l’enregistrement.

project_stops_skips = { $count ->
    [one] { NUMBER($count) } souvenir ne sera pas pris en compte lors de l’entretien nocturne.
    [many] { NUMBER($count) } de souvenirs ne seront pas pris en compte lors de l’entretien nocturne.
   *[other] { NUMBER($count) } souvenirs ne seront pas pris en compte lors de l’entretien nocturne.
}

project_title = Projet

project_use_default = Utiliser le pack par défaut

project_verifying_another = { $computer ->
    [unnamed] L’ordinateur demande déjà une autre confirmation. Réessayez quand elle sera terminée.
   *[other] { $computer } demande déjà une autre confirmation. Réessayez quand elle sera terminée.
}

project_version = Version { $version }

project_version_blocked = { $computer ->
    [unnamed] Cette version ne peut pas être utilisée sur l’ordinateur. Choisissez un autre pack de mémoire.
   *[other] Cette version ne peut pas être utilisée sur { $computer }. Choisissez un autre pack de mémoire.
}

project_waiting = { $computer ->
    [unnamed] En attente de l’ordinateur…
   *[other] En attente de { $computer }…
}

project_yes_clear = Effacer le type, puis confirmer que c’est vous

project_yes_default = Utiliser le pack par défaut, puis confirmer que c’est vous

project_yes_kind = Changer de type, puis confirmer que c’est vous

project_yes_pack = Utiliser « { $pack } », puis confirmer que c’est vous
