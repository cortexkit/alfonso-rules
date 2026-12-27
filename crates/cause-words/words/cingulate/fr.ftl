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
