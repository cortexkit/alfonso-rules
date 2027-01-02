app_too_old = Il faut pour cela une version plus récente d’Alfonso.
    .help = Mettez Alfonso à jour et réessayez.
approvals_unavailable = { $computer ->
        [here] Rien ne peut être approuvé en ce moment. Vos autorisations restent telles quelles.
        [unnamed] Rien ne peut être approuvé en ce moment sur l’ordinateur. Vos autorisations restent telles quelles.
       *[other] Rien ne peut être approuvé en ce moment sur { $computer }. Vos autorisations restent telles quelles.
    }
database_open_to_others = { $folder ->
        [missing] D’autres personnes qui ont un compte sur l’ordinateur peuvent lire les données de « { -approvals } ».
       *[other] D’autres personnes qui ont un compte sur l’ordinateur peuvent lire les données de « { -approvals } » dans { $folder }.
    }
    .help = Modifiez les droits d’accès au dossier qui contient ces données pour que personne d’autre ne puisse l’ouvrir.
modules_unknown = « { -approvals } » n’a pas pu savoir quelles parties de CortexKit sont présentes.
    .help = Réessayez dans un instant.
never_started = « { -approvals } » n’a encore jamais démarré, donc il n’y a rien à vérifier.
not_verified = Rien n’a été modifié, car la vérification de votre identité n’a pas abouti.
    .help = Réessayez.
permission_too_large = Cette autorisation ne peut pas être confirmée. Elle est trop longue ou en a remplacé trop d’anciennes.
    .help = Révoquez-la, puis accordez une autorisation plus restreinte si possible.
permissions_expired = { $count ->
        [0] Des autorisations pour vos autres ordinateurs ont expiré avant de pouvoir être envoyées.
        [one] Une autorisation pour vos autres ordinateurs a expiré avant de pouvoir être envoyée.
        [many] { $count } d’autorisations pour vos autres ordinateurs ont expiré avant de pouvoir être envoyées.
       *[other] { $count } autorisations pour vos autres ordinateurs ont expiré avant de pouvoir être envoyées.
    }
    .help = Vérifiez que ces ordinateurs sont en ligne et autorisez à nouveau quand la question vous sera posée.
removals_waiting = { $count ->
        [0] Vous avez révoqué des autorisations il y a plus de six jours, mais « { $module } » n’a pas encore confirmé la révocation de ces autorisations. D’ici là, elles y sont peut-être encore utilisées.
        [one] Vous avez révoqué une autorisation il y a plus de six jours, mais « { $module } » ne l’a pas encore confirmé. D’ici là, elle y est peut-être encore utilisée.
        [many] Vous avez révoqué { $count } d’autorisations il y a plus de six jours, mais « { $module } » n’a pas encore confirmé la révocation de ces autorisations. D’ici là, elles y sont peut-être encore utilisées.
       *[other] Vous avez révoqué { $count } autorisations il y a plus de six jours, mais « { $module } » n’a pas encore confirmé la révocation de ces autorisations. D’ici là, elles y sont peut-être encore utilisées.
    }
    .help = Démarrez la fonction « { $module } » ou relancez-la si elle est déjà en marche. Si vous l’avez désinstallée, vous n’avez rien à faire.
settings_unreadable = « { -approvals } » n’arrive pas à lire ses réglages. En attendant, vous devrez confirmer que c’est vous, même pour les approbations courantes.
    .help = Vérifiez les réglages de « { -approvals } ».
too_many_permissions = Il y a trop d’autorisations à confirmer en une seule fois.
    .help = Choisissez-en moins.

a_worker_wants_to_change = Un agent auxiliaire lancé par { $lead } veut modifier { $path }
a_worker_wants_to_change_in = Un agent auxiliaire lancé par { $lead } veut modifier { $count ->
        [one] { $count } fichier ou dossier dans { $folder }
        [many] { $count } de fichiers ou dossiers dans { $folder }
       *[other] { $count } fichiers ou dossiers dans { $folder }
    }
a_worker_wants_to_change_these = Un agent auxiliaire lancé par { $lead } veut modifier { $count ->
        [one] { $count } fichier ou dossier : { $paths }
        [many] { $count } de fichiers ou dossiers : { $paths }
       *[other] { $count } fichiers ou dossiers : { $paths }
    }
a_worker_wants_to_change_unnamed_file = Un agent auxiliaire lancé par { $lead } veut modifier un fichier, mais n’a pas dit lequel. N’autorisez cette demande que si vous vous y attendiez.
a_worker_wants_to_read = Un agent auxiliaire lancé par { $lead } veut lire { $path }
a_worker_wants_to_read_in = Un agent auxiliaire lancé par { $lead } veut lire { $count ->
        [one] { $count } fichier ou dossier dans { $folder }
        [many] { $count } de fichiers ou dossiers dans { $folder }
       *[other] { $count } fichiers ou dossiers dans { $folder }
    }
a_worker_wants_to_read_these = Un agent auxiliaire lancé par { $lead } veut lire { $count ->
        [one] { $count } fichier ou dossier : { $paths }
        [many] { $count } de fichiers ou dossiers : { $paths }
       *[other] { $count } fichiers ou dossiers : { $paths }
    }
a_worker_wants_to_read_unnamed_file = Un agent auxiliaire lancé par { $lead } veut lire un fichier, mais n’a pas dit lequel. N’autorisez cette demande que si vous vous y attendiez.
a_worker_wants_to_run = Un agent auxiliaire lancé par { $lead } veut exécuter cette commande : { $command }
action = Action
allow_changes_covered_for_worker = Jusqu’à ce que cet agent auxiliaire ait terminé, autoriser : modifier tout ce qui figure sous « S’applique à »
allow_changes_for_worker = Jusqu’à ce que cet agent auxiliaire ait terminé, autoriser : modifier { $file }
allow_changes_in_for_worker = Jusqu’à ce que cet agent auxiliaire ait terminé, autoriser : modifier tout ce qui est dans { $folder }
allow_commands_in_for_worker = Jusqu’à ce que cet agent auxiliaire ait terminé, autoriser : exécuter des commandes dans { $folder }
allow_commands_like_for_worker = Jusqu’à ce que cet agent auxiliaire ait terminé, autoriser : exécuter des commandes comme { $pattern }
allow_every_command_for_worker = Jusqu’à ce que cet agent auxiliaire ait terminé, autoriser : exécuter n’importe quelle commande
allow_once = Autoriser une fois
allow_reading_covered_for_worker = Jusqu’à ce que cet agent auxiliaire ait terminé, autoriser : lire tout ce qui figure sous « S’applique à »
allow_reading_for_worker = Jusqu’à ce que cet agent auxiliaire ait terminé, autoriser : lire { $file }
allow_reading_in_for_worker = Jusqu’à ce que cet agent auxiliaire ait terminé, autoriser : lire tout ce qui est dans { $folder }
allow_this_command_for_worker = Jusqu’à ce que cet agent auxiliaire ait terminé, autoriser : exécuter cette commande
always_allow_changes = Toujours autoriser : modifier { $file }
always_allow_changes_covered = Toujours autoriser : modifier tout ce qui figure sous « S’applique à »
always_allow_changes_in = Toujours autoriser : modifier tout ce qui est dans { $folder }
always_allow_changes_to_everything_in = Toujours autoriser : modifier tout ce qui est dans { $folder }
always_allow_commands_in = Toujours autoriser : exécuter des commandes dans { $folder }
always_allow_commands_like = Toujours autoriser : exécuter des commandes comme { $pattern }
always_allow_every_command = Toujours autoriser : exécuter n’importe quelle commande
always_allow_programs = Toujours autoriser ces programmes hors du bac à sable pour ce projet
always_allow_reading = Toujours autoriser : lire { $file }
always_allow_reading_covered = Toujours autoriser : lire tout ce qui figure sous « S’applique à »
always_allow_reading_everything_in = Toujours autoriser : lire tout ce qui est dans { $folder }
always_allow_reading_in = Toujours autoriser : lire tout ce qui est dans { $folder }
always_allow_this_command = Toujours autoriser : exécuter cette commande
always_let_programs_run_outside = Toujours autoriser : exécuter ces programmes hors du bac à sable dans ce projet
changes_files = Modifier des fichiers
command = Commande
command_not_read_in_full = « { -agent-foundational-toolkit } » n’a pas pu lire toutes les parties de cette commande, donc elle utilise peut-être des fichiers qui ne sont pas affichés ici.
covers = S’applique à
do_not_allow = Ne pas autoriser
do_not_run = Ne pas exécuter
everything = Tout
files_and_folders = Fichiers et dossiers
folder = Dossier
folder_and_everything = { $folder } et tout ce qui s’y trouve
fonso_note = Note du Fonso
fonso_permission = Autorisation pour un Fonso
macos_permission = Autorisation macOS
paths = Fichiers et dossiers
program_needs_folder = { $program } a besoin de l’autorisation de macOS pour accéder à { $folder }
reads_files = Lire des fichiers
reason = Raison
run_once = Exécuter une fois
run_one_command_outside_sandbox = Exécuter une commande hors du bac à sable ?
runs_command = Exécuter une commande
runs_outside_sandbox = { $level ->
        [credentials] S’exécute hors du bac à sable « Identifiants seulement », avec un accès complet à vos identifiants et à vos fichiers.
        [strict] S’exécute hors du bac à sable « Strict », avec un accès complet à vos identifiants et à vos fichiers.
       *[standard] S’exécute hors du bac à sable « Standard », avec un accès complet à vos identifiants et à vos fichiers.
    }
runs_outside_sandbox_level = { $level ->
        [credentials] S’exécute hors du bac à sable « Identifiants seulement », avec un accès complet à vos identifiants et à vos fichiers.
        [strict] S’exécute hors du bac à sable « Strict », avec un accès complet à vos identifiants et à vos fichiers.
       *[standard] S’exécute hors du bac à sable « Standard », avec un accès complet à vos identifiants et à vos fichiers.
    }
session_permission = Autorisation pour une discussion rapide
shell_command = Commande shell
until_worker_ends_changes = Jusqu’à ce que cet agent auxiliaire ait terminé, autoriser : modifier { $file }
until_worker_ends_changes_covered = Jusqu’à ce que cet agent auxiliaire ait terminé, autoriser : modifier tout ce qui figure sous « S’applique à »
until_worker_ends_changes_to_everything_in = Jusqu’à ce que cet agent auxiliaire ait terminé, autoriser : modifier tout ce qui est dans { $folder }
until_worker_ends_reading = Jusqu’à ce que cet agent auxiliaire ait terminé, autoriser : lire { $file }
until_worker_ends_reading_covered = Jusqu’à ce que cet agent auxiliaire ait terminé, autoriser : lire tout ce qui figure sous « S’applique à »
until_worker_ends_reading_everything_in = Jusqu’à ce que cet agent auxiliaire ait terminé, autoriser : lire tout ce qui est dans { $folder }
wants_to_change = { $who ->
        [named] { $asker ->
            [missing] Un Fonso veut modifier { $path }
           *[other] { $asker } veut modifier { $path }
        }
        [session] Une discussion rapide veut modifier { $path }
       *[unnamed] Un Fonso veut modifier { $path }
    }
wants_to_change_in = { $who ->
        [named] { $asker ->
            [missing] Un Fonso veut modifier { $count ->
                [one] { $count } fichier ou dossier dans { $folder }
                [many] { $count } de fichiers ou dossiers dans { $folder }
               *[other] { $count } fichiers ou dossiers dans { $folder }
            }
           *[other] { $asker } veut modifier { $count ->
                [one] { $count } fichier ou dossier dans { $folder }
                [many] { $count } de fichiers ou dossiers dans { $folder }
               *[other] { $count } fichiers ou dossiers dans { $folder }
            }
        }
        [session] Une discussion rapide veut modifier { $count ->
                [one] { $count } fichier ou dossier dans { $folder }
                [many] { $count } de fichiers ou dossiers dans { $folder }
               *[other] { $count } fichiers ou dossiers dans { $folder }
            }
       *[unnamed] Un Fonso veut modifier { $count ->
                [one] { $count } fichier ou dossier dans { $folder }
                [many] { $count } de fichiers ou dossiers dans { $folder }
               *[other] { $count } fichiers ou dossiers dans { $folder }
            }
    }
wants_to_change_these = { $who ->
        [named] { $asker ->
            [missing] Un Fonso veut modifier { $count ->
                [one] { $count } fichier ou dossier : { $paths }
                [many] { $count } de fichiers ou dossiers : { $paths }
               *[other] { $count } fichiers ou dossiers : { $paths }
            }
           *[other] { $asker } veut modifier { $count ->
                [one] { $count } fichier ou dossier : { $paths }
                [many] { $count } de fichiers ou dossiers : { $paths }
               *[other] { $count } fichiers ou dossiers : { $paths }
            }
        }
        [session] Une discussion rapide veut modifier { $count ->
                [one] { $count } fichier ou dossier : { $paths }
                [many] { $count } de fichiers ou dossiers : { $paths }
               *[other] { $count } fichiers ou dossiers : { $paths }
            }
       *[unnamed] Un Fonso veut modifier { $count ->
                [one] { $count } fichier ou dossier : { $paths }
                [many] { $count } de fichiers ou dossiers : { $paths }
               *[other] { $count } fichiers ou dossiers : { $paths }
            }
    }
wants_to_change_unknown = { $who ->
        [named] { $asker ->
            [missing] Un Fonso veut modifier un fichier, mais n’a pas dit lequel
           *[other] { $asker } veut modifier un fichier, mais n’a pas dit lequel
        }
        [session] Une discussion rapide veut modifier un fichier, mais n’a pas dit lequel
       *[unnamed] Un Fonso veut modifier un fichier, mais n’a pas dit lequel
    }
wants_to_change_unnamed_file = { $who ->
        [named] { $asker ->
            [missing] Un Fonso veut modifier un fichier, mais n’a pas dit lequel. N’autorisez cette demande que si vous vous y attendiez.
           *[other] { $asker } veut modifier un fichier, mais n’a pas dit lequel. N’autorisez cette demande que si vous vous y attendiez.
        }
        [session] Une discussion rapide veut modifier un fichier, mais n’a pas dit lequel. N’autorisez cette demande que si vous vous y attendiez.
       *[unnamed] Un Fonso veut modifier un fichier, mais n’a pas dit lequel. N’autorisez cette demande que si vous vous y attendiez.
    }
wants_to_read = { $who ->
        [named] { $asker ->
            [missing] Un Fonso veut lire { $path }
           *[other] { $asker } veut lire { $path }
        }
        [session] Une discussion rapide veut lire { $path }
       *[unnamed] Un Fonso veut lire { $path }
    }
wants_to_read_in = { $who ->
        [named] { $asker ->
            [missing] Un Fonso veut lire { $count ->
                [one] { $count } fichier ou dossier dans { $folder }
                [many] { $count } de fichiers ou dossiers dans { $folder }
               *[other] { $count } fichiers ou dossiers dans { $folder }
            }
           *[other] { $asker } veut lire { $count ->
                [one] { $count } fichier ou dossier dans { $folder }
                [many] { $count } de fichiers ou dossiers dans { $folder }
               *[other] { $count } fichiers ou dossiers dans { $folder }
            }
        }
        [session] Une discussion rapide veut lire { $count ->
                [one] { $count } fichier ou dossier dans { $folder }
                [many] { $count } de fichiers ou dossiers dans { $folder }
               *[other] { $count } fichiers ou dossiers dans { $folder }
            }
       *[unnamed] Un Fonso veut lire { $count ->
                [one] { $count } fichier ou dossier dans { $folder }
                [many] { $count } de fichiers ou dossiers dans { $folder }
               *[other] { $count } fichiers ou dossiers dans { $folder }
            }
    }
wants_to_read_these = { $who ->
        [named] { $asker ->
            [missing] Un Fonso veut lire { $count ->
                [one] { $count } fichier ou dossier : { $paths }
                [many] { $count } de fichiers ou dossiers : { $paths }
               *[other] { $count } fichiers ou dossiers : { $paths }
            }
           *[other] { $asker } veut lire { $count ->
                [one] { $count } fichier ou dossier : { $paths }
                [many] { $count } de fichiers ou dossiers : { $paths }
               *[other] { $count } fichiers ou dossiers : { $paths }
            }
        }
        [session] Une discussion rapide veut lire { $count ->
                [one] { $count } fichier ou dossier : { $paths }
                [many] { $count } de fichiers ou dossiers : { $paths }
               *[other] { $count } fichiers ou dossiers : { $paths }
            }
       *[unnamed] Un Fonso veut lire { $count ->
                [one] { $count } fichier ou dossier : { $paths }
                [many] { $count } de fichiers ou dossiers : { $paths }
               *[other] { $count } fichiers ou dossiers : { $paths }
            }
    }
wants_to_read_unknown = { $who ->
        [named] { $asker ->
            [missing] Un Fonso veut lire un fichier, mais n’a pas dit lequel
           *[other] { $asker } veut lire un fichier, mais n’a pas dit lequel
        }
        [session] Une discussion rapide veut lire un fichier, mais n’a pas dit lequel
       *[unnamed] Un Fonso veut lire un fichier, mais n’a pas dit lequel
    }
wants_to_read_unnamed_file = { $who ->
        [named] { $asker ->
            [missing] Un Fonso veut lire un fichier, mais n’a pas dit lequel. N’autorisez cette demande que si vous vous y attendiez.
           *[other] { $asker } veut lire un fichier, mais n’a pas dit lequel. N’autorisez cette demande que si vous vous y attendiez.
        }
        [session] Une discussion rapide veut lire un fichier, mais n’a pas dit lequel. N’autorisez cette demande que si vous vous y attendiez.
       *[unnamed] Un Fonso veut lire un fichier, mais n’a pas dit lequel. N’autorisez cette demande que si vous vous y attendiez.
    }
wants_to_run = { $who ->
        [named] { $asker ->
            [missing] Un Fonso veut exécuter cette commande : { $command }
           *[other] { $asker } veut exécuter cette commande : { $command }
        }
        [session] Une discussion rapide veut exécuter cette commande : { $command }
       *[unnamed] Un Fonso veut exécuter cette commande : { $command }
    }
worker_permission = Autorisation pour un agent auxiliaire

all_settings = « { $module } » : tous les réglages
also_in_worktrees = Aussi dans les copies de travail du projet
always_programs = Programmes toujours autorisés
answer_allowed = Autorisé
answer_always = Toujours autorisé
answer_deleted = Supprimé
answer_for_a_day = Autorisé pendant un jour
answer_for_an_hour = Autorisé pendant une heure
answer_for_this_run = Autorisé pour cette exécution
answer_for_this_task = Autorisé pour cette tâche
answer_for_this_worker = Autorisé jusqu’à ce que cet agent auxiliaire ait terminé
answer_in_part = Autorisé en partie
answer_not_allowed = Non autorisé
answer_once = Autorisé une fois
automation_version = Version { $version } sur { $computer }
back_to_version = Retour à la version
can_change = Peut modifier : { $what }
can_change_label = Peut modifier
can_read = Peut lire : { $what }
can_read_label = Peut lire
can_send = Peut envoyer : { $what }
can_send_label = Peut envoyer
computers = Ordinateurs
covers_fonso_only = S’applique seulement à ce Fonso, pas à ses agents auxiliaires
covers_workers = S’applique au Fonso et à tous ses agents auxiliaires
for_a_day = Pendant un jour
for_an_hour = Pendant une heure
history_change_files = { $count ->
    [one] Modifier { $count } fichier ou dossier
    [many] Modifier { $count } de fichiers ou dossiers
   *[other] Modifier { $count } fichiers ou dossiers
}
history_change_files_in = { $count ->
    [one] Modifier { $count } fichier ou dossier dans { $folder }
    [many] Modifier { $count } de fichiers ou dossiers dans { $folder }
   *[other] Modifier { $count } fichiers ou dossiers dans { $folder }
}
history_change_path = Modifier { $path }
history_change_service_settings = Modifier des réglages du service CortexKit
history_change_settings = Modifier des réglages de « { $module } »
history_change_settings_of_several = Modifier des réglages : { $modules }
history_change_unnamed_file = Modifier un fichier
history_deleted = Historique supprimé
history_give_program_more_access = Donner au programme « { $program } » plus d’accès au coffre
history_install_automation = Installer l’automatisation « { $automation } »
history_install_package = Installer { $package } v{ $version }
history_let_program_use_vault = Laisser le nouveau programme « { $program } » utiliser le coffre
history_permission = { $place ->
        [none] { $is ->
                [secret] Secret « { $subject } »
               *[named] { $subject }
            }
        [to] { $is ->
                [secret] Secret « { $subject } »
               *[named] { $subject }
            } { $resource ->
                [missing] (à un seul destinataire)
               *[other] (à { $resource })
            }
        [on] { $is ->
                [secret] Secret « { $subject } »
               *[named] { $subject }
            } { $resource ->
                [missing] (sur un seul site web)
               *[other] (sur { $resource })
            }
       *[in] { $is ->
                [secret] Secret « { $subject } »
               *[named] { $subject }
            } { $resource ->
                [missing] (à un seul endroit)
               *[other] ({ $resource })
            }
    } { $what ->
        [nothing] ·
        [named] : { $named }.
        [read] : lire.
        [change] : modifier.
        [send] : envoyer.
        [read_change] : lire et modifier.
        [read_send] : lire et envoyer.
        [change_send] : modifier et envoyer.
        [all_three] : lire, modifier et envoyer.
        [sent_only_to] { $places ->
                [missing] : envoi uniquement à certains destinataires.
               *[other] : envoi uniquement à { $places }.
            }
        [sign_in_to] { $places ->
                [missing] : pour se connecter à certains sites web.
               *[other] : pour se connecter à { $places }.
            }
       *[sudo_on] { $sudo_computer ->
                [missing] : pour sudo sur un ordinateur.
                [unnamed] : pour sudo sur un ordinateur.
               *[other] : pour sudo sur { $sudo_computer }.
            }
    } { $holder ->
        [fonso] { $who ->
                [missing] Pour un Fonso
               *[other] Pour { $who }
            }, { $computers ->
                [1] { $computer ->
                        [missing] sur un ordinateur
                        [unnamed] sur un ordinateur
                       *[other] sur { $computer }
                    }
                [one] sur { $computers } ordinateur
                [many] sur { $computers } d’ordinateurs
               *[other] sur { $computers } ordinateurs
            }
        [fonso_and_workers] { $who ->
                [missing] Pour un Fonso et tous ses agents auxiliaires
               *[other] Pour { $who } et tous ses agents auxiliaires
            }, { $computers ->
                [1] { $computer ->
                        [missing] sur un ordinateur
                        [unnamed] sur un ordinateur
                       *[other] sur { $computer }
                    }
                [one] sur { $computers } ordinateur
                [many] sur { $computers } d’ordinateurs
               *[other] sur { $computers } ordinateurs
            }
        [project] { $who ->
                [missing] Pour un projet
               *[other] Pour le projet « { $who } »
            }, { $computers ->
                [1] { $computer ->
                        [missing] sur un ordinateur
                        [unnamed] sur un ordinateur
                       *[other] sur { $computer }
                    }
                [one] sur { $computers } ordinateur
                [many] sur { $computers } d’ordinateurs
               *[other] sur { $computers } ordinateurs
            }
        [package] { $who ->
                [missing] Pour un paquet
               *[other] Pour le paquet « { $who } »
            }, { $computers ->
                [1] { $computer ->
                        [missing] sur un ordinateur
                        [unnamed] sur un ordinateur
                       *[other] sur { $computer }
                    }
                [one] sur { $computers } ordinateur
                [many] sur { $computers } d’ordinateurs
               *[other] sur { $computers } ordinateurs
            }
        [automation] { $who ->
                [missing] Pour une automatisation
               *[other] Pour l’automatisation « { $who } »
            }, { $computers ->
                [1] { $computer ->
                        [missing] sur un ordinateur
                        [unnamed] sur un ordinateur
                       *[other] sur { $computer }
                    }
                [one] sur { $computers } ordinateur
                [many] sur { $computers } d’ordinateurs
               *[other] sur { $computers } ordinateurs
            }
       *[computer] { $computers ->
                [1] { $computer ->
                        [missing] Pour un ordinateur entier
                        [unnamed] Pour un ordinateur entier
                       *[other] Pour tout l’ordinateur { $computer }
                    }
                [one] Pour { $computers } ordinateur entier
                [many] Pour { $computers } d’ordinateurs entiers
               *[other] Pour { $computers } ordinateurs entiers
            }
    }.
history_permissions = { $fonsos ->
        [missing] { $automations ->
            [missing] { $count ->
                [one] { $count } autorisation
                [many] { $count } d’autorisations
               *[other] { $count } autorisations
            }, { $computers ->
                [1] { $computer ->
                        [missing] sur un ordinateur
                        [unnamed] sur un ordinateur
                       *[other] sur { $computer }
                    }
                [one] sur { $computers } ordinateur
                [many] sur { $computers } d’ordinateurs
               *[other] sur { $computers } ordinateurs
            }
           *[other] { $count ->
                [one] { $count } autorisation
                [many] { $count } d’autorisations
               *[other] { $count } autorisations
            } pour { $automations ->
                [one] { $automations } automatisation
                [many] { $automations } d’automatisations
               *[other] { $automations } automatisations
            }, { $computers ->
                [1] { $computer ->
                        [missing] sur un ordinateur
                        [unnamed] sur un ordinateur
                       *[other] sur { $computer }
                    }
                [one] sur { $computers } ordinateur
                [many] sur { $computers } d’ordinateurs
               *[other] sur { $computers } ordinateurs
            }
        }
       *[other] { $automations ->
            [missing] { $count ->
                [one] { $count } autorisation
                [many] { $count } d’autorisations
               *[other] { $count } autorisations
            } pour { $fonsos ->
                [one] { $fonsos } Fonso
                [many] { $fonsos } de Fonsos
               *[other] { $fonsos } Fonsos
            }, { $computers ->
                [1] { $computer ->
                        [missing] sur un ordinateur
                        [unnamed] sur un ordinateur
                       *[other] sur { $computer }
                    }
                [one] sur { $computers } ordinateur
                [many] sur { $computers } d’ordinateurs
               *[other] sur { $computers } ordinateurs
            }
           *[other] { $count ->
                [one] { $count } autorisation
                [many] { $count } d’autorisations
               *[other] { $count } autorisations
            } pour { $fonsos ->
                [one] { $fonsos } Fonso
                [many] { $fonsos } de Fonsos
               *[other] { $fonsos } Fonsos
            } et { $automations ->
                [one] { $automations } automatisation
                [many] { $automations } d’automatisations
               *[other] { $automations } automatisations
            }, { $computers ->
                [1] { $computer ->
                        [missing] sur un ordinateur
                        [unnamed] sur un ordinateur
                       *[other] sur { $computer }
                    }
                [one] sur { $computers } ordinateur
                [many] sur { $computers } d’ordinateurs
               *[other] sur { $computers } ordinateurs
            }
        }
    }
history_read_files = { $count ->
    [one] Lire { $count } fichier ou dossier
    [many] Lire { $count } de fichiers ou dossiers
   *[other] Lire { $count } fichiers ou dossiers
}
history_read_files_in = { $count ->
    [one] Lire { $count } fichier ou dossier dans { $folder }
    [many] Lire { $count } de fichiers ou dossiers dans { $folder }
   *[other] Lire { $count } fichiers ou dossiers dans { $folder }
}
history_read_path = Lire { $path }
history_read_unnamed_file = Lire un fichier
history_recovery_file = Créer un fichier de récupération avec clé d’accès pour { $computer }
history_run_command = Exécuter : { $command }
history_run_command_more = Exécuter : { $command }…
history_run_outside_sandbox = Exécuter une commande hors du bac à sable
history_sign_in_with = Se connecter à { $places } avec « { $secret } »
history_use_secret = Utiliser « { $secret } » pour { $places }
history_use_secret_for_ssh = Utiliser « { $secret } » pour se connecter par SSH à { $user }@{ $host }
history_use_secret_for_sudo = Utiliser « { $secret } » pour sudo
history_use_secrets = { $count ->
        [one] Utiliser { $count } secret enregistré
        [many] Utiliser { $count } de secrets enregistrés
       *[other] Utiliser { $count } secrets enregistrés
    }
holder_computer = { $computer ->
    [missing] Cet ordinateur
    [unnamed] L’autre ordinateur
   *[other] { $computer }
}
how_long = Durée
may_read_category = Lire tous les secrets dans « { $category } »
may_read_entry = Lire « { $entry } »
may_see_category = Voir quels secrets se trouvent dans « { $category } », sans pouvoir les lire
may_see_entry = Voir que « { $entry } » existe, sans pouvoir le lire
module_declares = { $module ->
        [missing] Ce dont le module dit avoir besoin
       *[other] « { $module } » : ce dont le module dit avoir besoin
    }
named_in = { $subject } ({ $resource })
named_on = { $subject } (sur { $resource })
named_secret = Secret « { $secret } »
named_to = { $subject } (à { $resource })
new_program = Nouveau programme
once = Une fois
program = « { $module } » : programme { $program }
program_changed = « { $module } » : son programme a changé
project = Projet
reviewed_program = { $module ->
    [missing] Le programme approuvé
   *[other] « { $module } » : le programme approuvé
}
safety_level = Niveau de sécurité
sent_to = Envoi uniquement à { $places }
service_settings = { $module ->
        [missing] Le service CortexKit
       *[other] « { $module } » : le service CortexKit
    }
setting = Réglage
setting_name = { $project ->
        [missing] « { $module } » : { $setting }
       *[other] « { $module } » : { $setting } (projet « { $project } »)
    }
settings_file = Fichier de réglages
settings_file_accepted = Accepter { $file } dans { $folder } tel qu’il était alors
settings_file_changes = Modifier { $file } dans { $folder }
settings_file_deletion_accepted = Accepter que le fichier { $file } dans { $folder } ait été supprimé
settings_file_only = { $module ->
        [missing] Le fichier de réglages a changé, mais aucun réglage
       *[other] « { $module } » : le fichier de réglages a changé, mais aucun réglage
    }
sign_in_with_this_login = Se connecter avec cet identifiant
until_revoked = Jusqu’à ce que vous la révoquiez
used_by_ssh_for = Utilisé par SSH pour { $user }@{ $host } (port { $port })
used_by_sudo_on = Utilisé par sudo sur { $computer }

# A program receives a saved password. Only the name of the password is shown.
arguments = Arguments
history_use_secret_for_program = Utiliser « { $secret } » pour { $program }
no_arguments = aucun
program_file = Fichier réel du programme
program_path = Programme
used_by_program_on = Utilisé par { $program } sur { $computer }
warning = Avertissement
what_for = Pour quoi faire
a_permission_in = une autorisation dans « { $module } »
about = Concerne
all_computers = Tous les ordinateurs
and_more = { $count ->
    [one] et { $count } autre
    [many] et { $count } d’autres
   *[other] et { $count } autres
}
answer_allowed_again = De nouveau autorisé
answer_removed = Retiré
answer_revoked = Révoqué
by_ability_off = Désactivation de la capacité
by_ability_reduced = Réduction des choix de la capacité
by_command_line = Utilisation de la ligne de commande
history_allowed = Autorisé
history_denial_given = Un « Ne pas autoriser » défini
allowed_with = Autorisé par
set_with = Défini par
counts_on = S’applique sur
by_plugin_on = Activation de l’extension
by_server_added = Ajout du serveur d’outils
by_rule_added = Ajout de la règle
by_ability_on = Activation de la capacité
by_ability_widened = Élargissement des choix de la capacité
by_ability_changed = Modification des choix des capacités
by_command = Une commande (on ne sait pas qui l’a exécutée)
by_plugin_off = Désactivation de l’extension
by_plugin_only_read = Choix de « Lecture seule »
by_plugin_read_and_write = Choix de « Lecture et écriture »
by_server = Retrait du serveur d’outils
by_server_change = Acceptation d’une modification du serveur d’outils
do_not_allow_rule = Ne pas autoriser
every_fonso = Tous les Fonsos
everyone_in = Tout le monde dans « { $project } »
history_denial_removed = Un « Ne pas autoriser » retiré
history_denials_lifted = { $count ->
    [1] Un « Ne pas autoriser » annulé sur tous les ordinateurs
    [many] { $count } de règles « Ne pas autoriser » annulées sur tous les ordinateurs
   *[other] { $count } règles « Ne pas autoriser » annulées sur tous les ordinateurs
}
history_revoked = Révoqué
kept_by = Conservé par
module_name = { $module }
no_longer_counts = Ne s’applique plus
permission = Autorisation
removed_on = Retiré sur
removed_with = Retiré par
revoke_only_here = { $computer ->
    [here] Cela s’applique peut-être aussi sur vos autres ordinateurs. Cette version de CortexKit ne peut le révoquer que sur cet ordinateur.
    [unnamed] Cela s’applique peut-être aussi sur vos autres ordinateurs. La version de CortexKit de cet autre ordinateur ne peut le révoquer que là-bas.
   *[other] Cela s’applique peut-être aussi sur vos autres ordinateurs. La version de CortexKit sur { $computer } ne peut le révoquer que là-bas.
}
revoked_on = Révoqué sur
revoked_with = Révoqué par
stopped_by_a_denial = Sans effet pour le moment : un « Ne pas autoriser » l’empêche.
this_computer = { $computer ->
    [here] Cet ordinateur
    [unnamed] L’autre ordinateur
   *[other] { $computer }
}
you = Vous

recovery_transfer = Clé de récupération pour un autre ordinateur
give_recovery_key_question = Donner la clé de récupération de l’ordinateur { $sender } à l’ordinateur { $receiver } ?
recovery_transfer_from = De
recovery_transfer_to = À
computer_with_id = { $computer } ({ $id })
recovery_transfer_opens = Ce que la clé ouvre
recovery_key_opens = Toute sauvegarde dans le cloud ou copie d’un coffre protégée par cette clé, y compris les clés qui y figurent et ne sont conservées que sur un seul ordinateur.
recovery_transfer_later = Plus tard
recovery_key_stays = Retirer l’ordinateur { $receiver } ne permet pas de lui reprendre la clé
give_recovery_key = Donner la clé de récupération
decline = Refuser
