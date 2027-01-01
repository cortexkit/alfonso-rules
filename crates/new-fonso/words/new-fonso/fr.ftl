start = Nouveau Fonso…
start_detail = Choisissez un espace de travail et un projet avant de recruter le Fonso
create = Créer
new_fonso = Nouveau Fonso
choose_folder = Choisir le dossier du projet
pick = Choisir
back = Retour
made_new = { $name } (nouveau)

pick_workspace = Choisissez un espace de travail ou nommez-en un nouveau
pick_project = Choisissez un projet ou nommez-en un nouveau
pick_listed_workspace = Choisissez un espace de travail
pick_listed_project = Choisissez un projet
which_workspace = { $project ->
    [unnamed] Dans quel espace de travail placer ce projet ?
   *[other] Dans quel espace de travail placer { $project } ?
}
reading_workspaces = Chargement des espaces de travail…
workspaces_unread = Impossible de charger les espaces de travail pour le moment.
reading_projects = Chargement des projets…
projects_unread = Impossible de charger les projets pour le moment.

no_workspace = Sans espace de travail
unnamed_workspace = Espace de travail sans nom
unnamed_project = Projet sans nom
project_count = { $count ->
    [one] { NUMBER($count) } projet
    [many] { NUMBER($count) } de projets
   *[other] { NUMBER($count) } projets
}
fonso_count = { $count ->
    [one] { NUMBER($count) } Fonso
    [many] { NUMBER($count) } de Fonsos
   *[other] { NUMBER($count) } Fonsos
}
counts = { $projects } · { $fonsos }
known_by = { $names } · { $counts }
new_workspace = Nouvel espace de travail…
type_name = Saisissez le nom
create_workspace = Créer l’espace de travail « { $name } »
first_project_next = Créez ensuite le premier projet de cet espace
first_project_is = { $project ->
    [unnamed] Ce projet sera le premier de cet espace
   *[other] Premier projet : { $project }
}

no_project = Sans projet
no_project_detail = Pour les tâches hors projet
no_project_search = aucun
projects = Projets
other_projects = Autres projets
becomes_head = Sans responsable : le nouveau Fonso prendra la direction
joins_head = { $head ->
    [unnamed] Le nouveau Fonso rendra compte au responsable en place
   *[other] Le nouveau Fonso rendra compte à { $head }
}
in_workspace = { $workspace ->
    [missing] Sans espace de travail
   *[other] Dans { $workspace }
}
in_workspace_becomes_head = { $workspace ->
    [missing] Sans espace de travail · Sans responsable : le nouveau Fonso prendra la direction
   *[other] Dans { $workspace } · Sans responsable : le nouveau Fonso prendra la direction
}
in_workspace_joins_head = { $workspace ->
    [missing] { $head ->
        [unnamed] Sans espace de travail · Le nouveau Fonso rendra compte au responsable en place
       *[other] Sans espace de travail · Le nouveau Fonso rendra compte à { $head }
    }
   *[other] { $head ->
        [unnamed] Dans { $workspace } · Le nouveau Fonso rendra compte au responsable en place
       *[other] Dans { $workspace } · Le nouveau Fonso rendra compte à { $head }
    }
}
from_folder = Nouveau projet à partir d’un dossier…
opens_folder_picker = Ouvre le sélecteur de dossiers
without_folder = Nouveau projet sans dossier…
new_project = Nouveau projet…
create_project = Créer le projet « { $name } »
without_folder_detail = Sans dossier : pour les tâches sans code ni fichiers
workspace = Espace de travail
workspace_head = { $workspace ->
    [unnamed] Responsable de l’espace de travail
   *[other] Responsable de l’espace de travail { $workspace }
}
leads = { $workspace ->
    [unnamed] Dirige tous les projets de cet espace de travail et vous rend compte
   *[other] Dirige tous les projets de l’espace de travail { $workspace } et vous rend compte
}

another_computer = Sur un autre ordinateur…
project_on_computer = Créez d’abord le projet sur l’ordinateur « { $computer } »
project_on_other_computers = Créez d’abord le projet sur un autre de vos ordinateurs
another_computer_search = serveur

own_project = { $name } aura son propre projet, avec le même nom.
own_project_unnamed = Le nouveau Fonso aura son propre projet, avec le même nom.
making_project = Création du projet…
making_both = Création de l’espace de travail et du projet…
project_taken = Il existe déjà un projet nommé « { $name } ». Choisissez-le ou utilisez un autre nom.
workspace_taken = Il existe déjà un espace de travail nommé « { $name } ». Choisissez-le ou utilisez un autre nom.
no_project_taken = Il existe déjà un projet nommé « { $name } ». Donnez un autre nom au Fonso ou choisissez un projet.
no_project_too_long = Le nom d’un projet peut comporter { $count } caractères au maximum. Donnez un nom plus court au Fonso ou choisissez un projet.
workspace_gone = Cet espace de travail n’existe plus. Choisissez-en un autre.
name_characters = Ce nom contient des caractères non autorisés.
maybe_made = On ne sait pas si le projet a été créé. Réessayez : aucun doublon ne sera créé.
not_made = Impossible de confirmer que c’est vous. Rien n’a été créé.
made_not_hired = Le projet « { $name } » a bien été créé, mais personne n’a encore été recruté.
