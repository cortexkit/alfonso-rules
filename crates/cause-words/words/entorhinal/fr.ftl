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
        [missing] L’ordinateur perdu était synchronisé avec d’autres de vos ordinateurs. Connectez l’ordinateur sur lequel vous voulez restaurer la sauvegarde à l’un d’eux, puis relancez la restauration.
       *[other] L’ordinateur perdu était synchronisé avec d’autres de vos ordinateurs. Connectez l’ordinateur sur lequel vous voulez restaurer la sauvegarde à { $computer }, puis relancez la restauration.
    }
other_group = Cette sauvegarde ne peut pas être restaurée sur un ordinateur déjà synchronisé avec d’autres.
    .help = Restaurez-la sur un ordinateur qui n’est synchronisé avec aucun autre.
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
computer_removed = { $computer ->
        [here] Cet ordinateur a été retiré de votre compte. Ses Fonsos n’y travaillent donc pas pour l’instant.
        [unnamed] L’ordinateur a été retiré de votre compte. Ses Fonsos n’y travaillent donc pas pour l’instant.
       *[other] { $computer } a été retiré de votre compte. Ses Fonsos n’y travaillent donc pas pour l’instant.
    }
    .help = { $computer ->
        [here] Ils travaillent peut-être déjà sur un autre de vos ordinateurs. Si vous voulez les laisser travailler de nouveau ici, ouvrez « Ordinateurs » sur cet ordinateur pour les y autoriser.
        [unnamed] Ils travaillent peut-être déjà sur un autre de vos ordinateurs. Si vous voulez les laisser travailler de nouveau sur l’ordinateur retiré, ouvrez-y « Ordinateurs » pour les y autoriser.
       *[other] Ils travaillent peut-être déjà sur un autre de vos ordinateurs. Si vous voulez les laisser travailler de nouveau sur { $computer }, ouvrez-y « Ordinateurs » pour les y autoriser.
    }
rest_changed = { $computer ->
        [here] La situation de cet ordinateur a changé depuis que vous avez ouvert « Ordinateurs ».
        [unnamed] La situation de l’ordinateur a changé depuis que vous avez ouvert « Ordinateurs ».
       *[other] La situation de { $computer } a changé depuis que vous avez ouvert « Ordinateurs ».
    }
    .help = { $computer ->
        [here] Rouvrez « Ordinateurs » et vérifiez si les Fonsos ne peuvent toujours pas travailler ici. Si c’est le cas, vous pouvez les y autoriser de nouveau.
        [unnamed] Rouvrez « Ordinateurs » sur l’ordinateur concerné et vérifiez si ses Fonsos ne peuvent toujours pas y travailler. Si c’est le cas, vous pouvez les y autoriser de nouveau.
       *[other] Rouvrez « Ordinateurs » sur { $computer } et vérifiez si ses Fonsos ne peuvent toujours pas y travailler. Si c’est le cas, vous pouvez les y autoriser de nouveau.
    }
not_resting = { $computer ->
        [here] Les Fonsos peuvent déjà travailler sur cet ordinateur.
        [unnamed] Les Fonsos peuvent déjà travailler sur l’ordinateur.
       *[other] Les Fonsos peuvent déjà travailler sur { $computer }.
    }
    .help = { $computer ->
        [here] Vous n’avez pas besoin de les autoriser à nouveau à travailler ici.
        [unnamed] Vous n’avez pas besoin de les autoriser à nouveau à y travailler.
       *[other] Vous n’avez pas besoin de les autoriser à nouveau à y travailler.
    }
join_residence_unknown = { $computer ->
        [here] { $fonsos ->
                [one] Cet ordinateur ne peut pas être synchronisé avec vos autres ordinateurs, car on ne sait pas sur quel ordinateur travaille ce Fonso : { $fonsos }.
               *[other] Cet ordinateur ne peut pas être synchronisé avec vos autres ordinateurs, car on ne sait pas sur quels ordinateurs travaillent ces Fonsos : { $fonsos }.
            }
        [unnamed] { $fonsos ->
                [one] L’ordinateur ne peut pas être synchronisé avec vos autres ordinateurs, car on ne sait pas sur quel ordinateur travaille ce Fonso : { $fonsos }.
               *[other] L’ordinateur ne peut pas être synchronisé avec vos autres ordinateurs, car on ne sait pas sur quels ordinateurs travaillent ces Fonsos : { $fonsos }.
            }
       *[other] { $fonsos ->
                [one] { $computer } ne peut pas être synchronisé avec vos autres ordinateurs, car on ne sait pas sur quel ordinateur travaille ce Fonso : { $fonsos }.
               *[other] { $computer } ne peut pas être synchronisé avec vos autres ordinateurs, car on ne sait pas sur quels ordinateurs travaillent ces Fonsos : { $fonsos }.
            }
    }
    .help = { $computer ->
        [here] L’ancien ordinateur principal de cet ordinateur pourrait l’indiquer, mais il n’est pas joignable. Si vous l’avez encore, allumez-le, puis réessayez.
        [unnamed] L’ancien ordinateur principal de l’ordinateur concerné pourrait l’indiquer, mais il n’est pas joignable. Si vous l’avez encore, allumez-le, puis réessayez.
       *[other] L’ancien ordinateur principal de { $computer } pourrait l’indiquer, mais il n’est pas joignable. Si vous l’avez encore, allumez-le, puis réessayez.
    }
shared_list_not_reached = { $computer ->
        [here] Les données sur les Fonsos et les projets qui se trouvent sur cet ordinateur ont été copiées depuis un autre ordinateur. Elles ne sont pas encore utilisables, car aucun des ordinateurs avec lesquels elles étaient synchronisées n’est joignable.
        [unnamed] Les données sur les Fonsos et les projets qui se trouvent sur l’ordinateur ont été copiées depuis un autre ordinateur. Elles ne sont pas encore utilisables, car aucun des ordinateurs avec lesquels elles étaient synchronisées n’est joignable.
       *[other] Les données sur les Fonsos et les projets qui se trouvent sur { $computer } ont été copiées depuis un autre ordinateur. Elles ne sont pas encore utilisables, car aucun des ordinateurs avec lesquels elles étaient synchronisées n’est joignable.
    }
    .help = { $computer ->
        [here] Allumez l’un d’eux et assurez-vous qu’il est connecté à cet ordinateur. Rien n’a été modifié.
        [unnamed] Allumez l’un d’eux et assurez-vous qu’il est connecté à l’ordinateur qui a les données copiées. Rien n’a été modifié.
       *[other] Allumez l’un d’eux et assurez-vous qu’il est connecté à { $computer }. Rien n’a été modifié.
    }
theme_not_listed = Le Catalogue ne propose pas ce thème pour le moment.
    .help = Choisissez un autre thème ou réessayez plus tard.
package_removed = CortexKit a retiré du Catalogue cette version du thème.
    .help = Choisissez une autre version ou un autre thème.
version_withdrawn = L’éditeur ne propose plus cette version du thème.
    .help = Choisissez une autre version ou un autre thème.
theme_service_unreachable = Le Catalogue est injoignable pour le moment.
    .help = Vérifiez la connexion internet, puis réessayez.
theme_disk_full = { $computer ->
        [here] Cet ordinateur n’a pas assez d’espace libre sur le disque pour le thème.
        [unnamed] L’ordinateur n’a pas assez d’espace libre sur le disque pour le thème.
       *[other] { $computer } n’a pas assez d’espace libre sur le disque pour le thème.
    }
    .help = Libérez de la place, puis réessayez.
theme_package_broken = Le thème n’a pas été utilisé, car il y a un problème avec ses fichiers.
    .help = Réessayez plus tard ou choisissez un autre thème.
theme_changed = Le thème a été mis à jour pendant son ouverture.
    .help = Ouvrez-le à nouveau.
ask_create_project = Créer le projet « { $name } » sur « { $computer } » ?
ask_create_project_in = Créer le projet « { $name } » dans l’espace de travail « { $workspace } » sur « { $computer } » ?
ask_create_project_and_workspace = Créer l’espace de travail « { $workspace } » sur « { $computer } » et y créer le projet « { $name } » ?
ask_create_workspace = Créer l’espace de travail « { $name } » sur « { $computer } » ?
ask_move_project_to_workspace = Sur « { $computer } », déplacer le projet « { $name } » dans l’espace de travail « { $workspace } » ?
ask_move_project_and_end_links = Déplacer le projet « { $name } » vers l’espace « { $workspace } » sur « { $computer } » ? { $fonso_2 ->
        [missing] { $report_workspace ->
                [missing] { $more ->
                        [missing] « { $fonso } » dépendra de vous, et non plus de « { $supervisor } ».
                        [1] Dépendront de vous : « { $fonso } », non de « { $supervisor } » ; un autre.
                        [many] Dépendront de vous : « { $fonso } », non de « { $supervisor } » ; { $more } d’autres.
                       *[other] Dépendront de vous : « { $fonso } », non de « { $supervisor } » ; { $more } autres.
                    }
               *[other] { $more ->
                        [missing] « { $fonso } » dépendra de vous, et non plus de « { $supervisor } » (« { $report_workspace } »).
                        [1] Dépendront de vous : « { $fonso } », non de « { $supervisor } » (« { $report_workspace } ») ; un autre.
                        [many] Dépendront de vous : « { $fonso } », non de « { $supervisor } » (« { $report_workspace } ») ; { $more } d’autres.
                       *[other] Dépendront de vous : « { $fonso } », non de « { $supervisor } » (« { $report_workspace } ») ; { $more } autres.
                    }
            }
       *[other] { $supervisor_2 ->
                [missing] Dépendront de vous : « { $fonso } », non de « { $supervisor } » ; « { $fonso_2 } », non d’un autre Fonso.
               *[other] { $report_workspace ->
                        [missing] { $report_workspace_2 ->
                                [missing] { $more ->
                                        [missing] Dépendront de vous : « { $fonso } », non de « { $supervisor } » ; « { $fonso_2 } », non de « { $supervisor_2 } ».
                                        [1] Dépendront de vous : « { $fonso } », non de « { $supervisor } » ; « { $fonso_2 } », non de « { $supervisor_2 } » ; un autre.
                                        [many] Dépendront de vous : « { $fonso } », non de « { $supervisor } » ; « { $fonso_2 } », non de « { $supervisor_2 } » ; { $more } d’autres.
                                       *[other] Dépendront de vous : « { $fonso } », non de « { $supervisor } » ; « { $fonso_2 } », non de « { $supervisor_2 } » ; { $more } autres.
                                    }
                               *[other] { $more ->
                                        [missing] Dépendront de vous : « { $fonso } », non de « { $supervisor } » ; « { $fonso_2 } », non de « { $supervisor_2 } » (« { $report_workspace_2 } »).
                                        [1] Dépendront de vous : « { $fonso } », non de « { $supervisor } » ; « { $fonso_2 } », non de « { $supervisor_2 } » (« { $report_workspace_2 } ») ; un autre.
                                        [many] Dépendront de vous : « { $fonso } », non de « { $supervisor } » ; « { $fonso_2 } », non de « { $supervisor_2 } » (« { $report_workspace_2 } ») ; { $more } d’autres.
                                       *[other] Dépendront de vous : « { $fonso } », non de « { $supervisor } » ; « { $fonso_2 } », non de « { $supervisor_2 } » (« { $report_workspace_2 } ») ; { $more } autres.
                                    }
                            }
                       *[other] { $report_workspace_2 ->
                                [missing] { $more ->
                                        [missing] Dépendront de vous : « { $fonso } », non de « { $supervisor } » (« { $report_workspace } ») ; « { $fonso_2 } », non de « { $supervisor_2 } ».
                                        [1] Dépendront de vous : « { $fonso } », non de « { $supervisor } » (« { $report_workspace } ») ; « { $fonso_2 } », non de « { $supervisor_2 } » ; un autre.
                                        [many] Dépendront de vous : « { $fonso } », non de « { $supervisor } » (« { $report_workspace } ») ; « { $fonso_2 } », non de « { $supervisor_2 } » ; { $more } d’autres.
                                       *[other] Dépendront de vous : « { $fonso } », non de « { $supervisor } » (« { $report_workspace } ») ; « { $fonso_2 } », non de « { $supervisor_2 } » ; { $more } autres.
                                    }
                               *[other] { $more ->
                                        [missing] Dépendront de vous : « { $fonso } », non de « { $supervisor } » (« { $report_workspace } ») ; « { $fonso_2 } », non de « { $supervisor_2 } » (« { $report_workspace_2 } »).
                                        [1] Dépendront de vous : « { $fonso } », non de « { $supervisor } » (« { $report_workspace } ») ; « { $fonso_2 } », non de « { $supervisor_2 } » (« { $report_workspace_2 } ») ; un autre.
                                        [many] Dépendront de vous : « { $fonso } », non de « { $supervisor } » (« { $report_workspace } ») ; « { $fonso_2 } », non de « { $supervisor_2 } » (« { $report_workspace_2 } ») ; { $more } d’autres.
                                       *[other] Dépendront de vous : « { $fonso } », non de « { $supervisor } » (« { $report_workspace } ») ; « { $fonso_2 } », non de « { $supervisor_2 } » (« { $report_workspace_2 } ») ; { $more } autres.
                                    }
                            }
                    }
            }
    }
ask_mail_assign = Autoriser « { $fonso } » à lire les e-mails adressés à « { $address } » sur « { $computer } » ?
ask_mail_assign_and_limit = Autoriser « { $fonso } » à lire les e-mails adressés à « { $address } » sur « { $computer } » et lui retirer l’accès aux autres e-mails sur tous les ordinateurs ?
ask_mail_move = Réattribuer à « { $fonso } » les e-mails adressés à « { $address } » sur « { $computer } » ?
ask_mail_move_and_limit = Réattribuer à « { $fonso } » les e-mails adressés à « { $address } » sur « { $computer } » et lui retirer l’accès aux autres e-mails sur tous les ordinateurs ?
ask_mail_widen = Autoriser « { $fonso } » à lire sur « { $computer } » des e-mails adressés à « { $address } » auxquels il n’a pas accès actuellement ?
ask_mail_lift_limit = Autoriser « { $fonso } » à utiliser de nouveau tous les e-mails via Gmail et Apple Mail, sur chaque ordinateur qui le permet ?
ask_mail_end_all_and_lift = Rendre à « { $fonso } » l’accès en lecture à tous les e-mails autorisés ? Ce Fonso ne gérera plus « { $addresses } ».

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
