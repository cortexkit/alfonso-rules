agent_coordination_not_running = Attendez le démarrage de « Coordination des agents »
    .help = Ensuite, resélectionnez le nouveau dossier du projet.

agent_coordination_too_old = Mettez d’abord à jour « Coordination des agents »
    .help = Ensuite, resélectionnez le nouveau dossier du projet.

agents_and_projects_too_old = Mettez d’abord à jour « Fonsos et projets »
    .help = Ensuite, resélectionnez le nouveau dossier du projet.

fonsos_not_taken_over = Reprendre les Fonsos de la sauvegarde
    .help = La sauvegarde n’indique pas de quel ordinateur elle provient. Les Fonsos n’ont donc pas été repris automatiquement. Vous pouvez le faire sous « Ordinateurs ».

connect_first = { $computer ->
        [missing] Connectez d’abord l’ordinateur à un autre des vôtres
       *[other] Connectez d’abord l’ordinateur à { $computer }
    }
    .help = { $computer ->
        [missing] L’ordinateur perdu partageait ses Fonsos avec d’autres de vos ordinateurs. Connectez l’ordinateur sur lequel vous voulez restaurer la sauvegarde à l’un d’eux, puis relancez la restauration.
       *[other] L’ordinateur perdu partageait ses Fonsos avec d’autres de vos ordinateurs. Connectez l’ordinateur sur lequel vous voulez restaurer la sauvegarde à { $computer }, puis relancez la restauration.
    }
other_group = Cette sauvegarde ne peut pas être restaurée sur un ordinateur qui fait déjà partie d’un groupe avec d’autres ordinateurs.
    .help = Restaurez-la sur un ordinateur qui ne fait pas partie d’un tel groupe.
fonsos_waiting_for_fleet = Attendez que votre ordinateur principal soit joignable
    .help = Les Fonsos de l’ordinateur perdu reviendront alors automatiquement. Si l’ordinateur principal est éteint, allumez-le.
projects_need_folder = { $projects ->
        [one] Choisissez un dossier pour le projet { $projects }
       *[other] Choisissez des dossiers pour les projets { $projects }
    }
    .help = { $projects ->
        [one] { $computer ->
                [here] Son dossier était sur l’ordinateur perdu. Choisissez où se trouvent les fichiers du projet sur cet ordinateur. S’ils n’y sont pas encore, récupérez-les d’abord là où vous les conservez.
                [unnamed] Son dossier était sur l’ordinateur perdu. Choisissez où se trouvent les fichiers du projet sur l’ordinateur qui a reçu la sauvegarde. S’ils n’y sont pas encore, récupérez-les d’abord là où vous les conservez.
               *[other] Son dossier était sur l’ordinateur perdu. Choisissez où se trouvent les fichiers du projet sur { $computer }. S’ils n’y sont pas encore, récupérez-les d’abord là où vous les conservez.
            }
       *[other] { $computer ->
                [here] Leurs dossiers étaient sur l’ordinateur perdu. Choisissez où se trouvent les fichiers de chaque projet sur cet ordinateur. S’ils n’y sont pas encore, récupérez-les d’abord là où vous les conservez.
                [unnamed] Leurs dossiers étaient sur l’ordinateur perdu. Choisissez où se trouvent les fichiers de chaque projet sur l’ordinateur qui a reçu la sauvegarde. S’ils n’y sont pas encore, récupérez-les d’abord là où vous les conservez.
               *[other] Leurs dossiers étaient sur l’ordinateur perdu. Choisissez où se trouvent les fichiers de chaque projet sur { $computer }. S’ils n’y sont pas encore, récupérez-les d’abord là où vous les conservez.
            }
    }
recovery_open = Vous ne pouvez pas encore choisir un nouvel ordinateur principal : vos ordinateurs regroupent encore les autorisations qui s’appliquent à chacun d’eux. Ordinateurs qui n’ont pas terminé : { $computers }.
    .help = Attendez que ce soit terminé, puis choisissez le nouvel ordinateur principal.
move_part_not_on_target = Le Fonso a besoin de « { $part } », qui n’est pas disponible sur { $computer }.
    .help = Sur { $computer }, vérifiez dans Alfonso que cette partie de CortexKit est installée et qu’elle fonctionne. Réessayez ensuite de déplacer le Fonso.
name_taken_in_workspace = { $project ->
        [missing] L’espace de travail « { $workspace } » a déjà un Fonso nommé { $name }.
       *[other] L’espace de travail « { $workspace } » a déjà un Fonso nommé { $name }, dans le projet « { $project } ».
    }
    .help = Un Fonso du projet que vous voulez déplacer porte le même nom. Donnez un autre nom à l’un des deux, puis déplacez à nouveau le projet.
reports_across_workspaces = { $workspace ->
        [missing] { $fonso } dépend de { $supervisor }, qui reste dans son espace de travail.
       *[other] { $fonso } dépend de { $supervisor }, qui reste dans l’espace de travail « { $workspace } ».
    }
    .help = Les deux doivent être dans le même espace de travail. Faites dépendre { $fonso } d’un autre Fonso, puis déplacez à nouveau le projet.
more_reports_across_workspaces = { $count ->
        [0] D’autres Fonsos dépendent de quelqu’un qui reste dans son espace de travail.
        [one] Un autre Fonso dépend de quelqu’un qui reste dans son espace de travail.
        [many] { $count } d’autres Fonsos dépendent de quelqu’un qui reste dans son espace de travail.
       *[other] { $count } autres Fonsos dépendent de quelqu’un qui reste dans son espace de travail.
    }
ask_create_project = Créer le projet « { $name } » sur « { $computer } » ?
ask_create_project_in = Créer le projet « { $name } » dans l’espace de travail « { $workspace } » sur « { $computer } » ?
ask_create_project_and_workspace = Créer l’espace de travail « { $workspace } » sur « { $computer } » et y créer le projet « { $name } » ?
ask_create_workspace = Créer l’espace de travail « { $name } » sur « { $computer } » ?
ask_move_project_to_workspace = Sur « { $computer } », déplacer le projet « { $name } » dans l’espace de travail « { $workspace } » ?
ask_mail_assign = Autoriser « { $fonso } » à lire les e-mails adressés à « { $address } » sur « { $computer } » ?
ask_mail_assign_and_limit = Autoriser « { $fonso } » à lire les e-mails adressés à « { $address } » sur « { $computer } » et lui retirer l’accès aux autres e-mails sur tous les ordinateurs ?
ask_mail_move = Réattribuer à « { $fonso } » les e-mails adressés à « { $address } » sur « { $computer } » ?
ask_mail_move_and_limit = Réattribuer à « { $fonso } » les e-mails adressés à « { $address } » sur « { $computer } » et lui retirer l’accès aux autres e-mails sur tous les ordinateurs ?
ask_mail_widen = Autoriser « { $fonso } » à lire sur « { $computer } » des e-mails adressés à « { $address } » auxquels il n’a pas accès actuellement ?
ask_mail_lift_limit = Autoriser « { $fonso } » à utiliser de nouveau tous les e-mails via Gmail et Apple Mail, sur chaque ordinateur qui le permet ?

always_approve_for_workspace = Toujours autoriser l’ajout de projets à cet espace de travail
approve_once = Autoriser une fois
approve_outside_publishers_here = Si vous l’autorisez, cet ordinateur fera aussi confiance aux éditeurs externes nommés ici, pour cette installation uniquement.
approve_project_folder_here = Tous les Fonsos de cet ordinateur pourront alors utiliser le dossier du projet.
catalog_kind = { $kind ->
    [ability] Capacités
    [flow] Automatisations
    [memory_profile] Profils de mémoire
    [persona] Personas
    [plugin] Extensions
    [role] Rôles
   *[skill] Compétences
}
catalog_module_kind = { $kind ->
    [ability] Capacités ({ $name })
    [flow] Automatisations ({ $name })
    [memory_profile] Profils de mémoire ({ $name })
    [persona] Personas ({ $name })
    [plugin] Extensions ({ $name })
    [role] Rôles ({ $name })
   *[skill] Compétences ({ $name })
}
create_workspace_prompt = { $caller } veut créer l’espace de travail « { $target } ».
create_workspace_title = { $caller } : créer l’espace de travail { $target }
deny = Ne pas autoriser
github_skill_commit = Commit : { $commit }
github_skill_hash = SHA-256 : { $hash }
github_skill_label = Compétence de GitHub ({ -fonsos-and-projects })
github_skill_not_checked = Provient de GitHub. CortexKit ne la vérifie pas et ne peut pas la retirer de la circulation.
install_has_unapproved_publisher = L’installation comprend des paquets d’un éditeur externe que vous n’avez pas encore approuvé.
install_packages_prompt = { $caller } veut installer { $target }.
install_packages_title = { $caller } : installer { $target }
outside_publisher = Éditeur externe
project_kind = Type de projet
register_project_prompt = { $caller } veut ajouter le projet « { $target } ».
register_project_title = { $caller } : ajouter le projet { $target }
trust_publisher_for_install = Installer et faire confiance à cet éditeur cette fois seulement
