folder_unreadable = Les données de cette partie ont été récupérées depuis la sauvegarde, mais cette copie ne peut pas être lue. Les données de cette partie sur l’ordinateur n’ont donc pas été remplacées.
    .help = Relancez la restauration de vos données. Elles seront alors récupérées à nouveau depuis la sauvegarde.
here_unreadable = { $computer ->
        [here] Il y a déjà des données de cette partie sur cet ordinateur, mais elles ne peuvent pas être lues. Elles n’ont donc pas été remplacées.
        [unnamed] Il y a déjà des données de cette partie sur l’ordinateur, mais elles ne peuvent pas être lues. Elles n’ont donc pas été remplacées.
       *[other] Il y a déjà des données de cette partie sur { $computer }, mais elles ne peuvent pas être lues. Elles n’ont donc pas été remplacées.
    }
    .help = Laissez { -cortexkit } se vérifier lui-même pour trouver le problème.
in_use = Les données de cette partie sont encore utilisées, donc elles n’ont pas été remplacées.
    .help = Réessayez dans un instant.
no_destination = { -cortexkit } ne sait pas où vont les données de cette partie qui sont dans la sauvegarde, donc rien n’a été remplacé dans cette partie. L’erreur vient de nous, pas de vous.
    .help = Envoyez un rapport de diagnostic pour que la cause puisse être trouvée.
no_room = Il n’y a pas assez d’espace libre sur le disque pour les données de cette partie qui sont dans la sauvegarde.
    .help = { $needs_bytes ->
        [missing] Libérez de la place, puis réessayez.
       *[other] { $free_bytes ->
            [missing] Il faut { $needs_bytes }. Libérez de la place, puis réessayez.
           *[other] Il faut { $needs_bytes }, et il reste { $free_bytes }. Libérez de la place, puis réessayez.
        }
    }
other_module = Ce qui est venu de la sauvegarde appartient à une autre partie de { -cortexkit } et n’a donc pas été utilisé. L’erreur vient de nous, pas de vous.
    .help = Envoyez un rapport de diagnostic pour que la cause puisse être trouvée.
plan_changed = { $computer ->
        [here] Quelque chose a changé sur cet ordinateur depuis que vous avez confirmé ce qui devait être supprimé. Les données de cette partie n’ont donc pas été supprimées.
        [unnamed] Quelque chose a changé sur l’ordinateur depuis que vous avez confirmé ce qui devait être supprimé. Les données de cette partie n’ont donc pas été supprimées.
       *[other] Quelque chose a changé sur { $computer } depuis que vous avez confirmé ce qui devait être supprimé. Les données de cette partie n’ont donc pas été supprimées.
    }
    .help = Regardez ce qui serait supprimé maintenant, et confirmez-le encore une fois si rien de tout cela ne vous est utile.
run_unknown = { -cortexkit } ne trouve pas la restauration dont cette étape fait partie, donc rien n’a été remplacé dans cette partie. L’erreur vient de nous, pas de vous.
    .help = Envoyez un rapport de diagnostic pour que la cause puisse être trouvée.
undelivered = { $computer ->
        [here] { $module ->
            [missing] { $to_computer ->
                [missing] Quelque chose sur cet ordinateur doit encore partir vers une autre partie de { -cortexkit } ou vers un autre ordinateur. Pour que cela ne se perde pas, rien n’a été remplacé.
                [unnamed] Quelque chose sur cet ordinateur doit encore partir vers un autre ordinateur. Pour que cela ne se perde pas, rien n’a été remplacé.
               *[other] Quelque chose sur cet ordinateur doit encore partir vers { $to_computer }. Pour que cela ne se perde pas, rien n’a été remplacé.
            }
           *[other] Quelque chose sur cet ordinateur doit encore partir vers « { $module } ». Pour que cela ne se perde pas, rien n’a été remplacé.
        }
        [unnamed] { $module ->
            [missing] { $to_computer ->
                [missing] Quelque chose sur l’ordinateur doit encore partir vers une autre partie de { -cortexkit } ou vers un autre ordinateur. Pour que cela ne se perde pas, rien n’a été remplacé.
                [unnamed] Quelque chose sur l’ordinateur doit encore partir vers un autre ordinateur. Pour que cela ne se perde pas, rien n’a été remplacé.
               *[other] Quelque chose sur l’ordinateur doit encore partir vers { $to_computer }. Pour que cela ne se perde pas, rien n’a été remplacé.
            }
           *[other] Quelque chose sur l’ordinateur doit encore partir vers « { $module } ». Pour que cela ne se perde pas, rien n’a été remplacé.
        }
       *[other] { $module ->
            [missing] { $to_computer ->
                [missing] Quelque chose sur { $computer } doit encore partir vers une autre partie de { -cortexkit } ou vers un autre ordinateur. Pour que cela ne se perde pas, rien n’a été remplacé.
                [unnamed] Quelque chose sur { $computer } doit encore partir vers un autre ordinateur. Pour que cela ne se perde pas, rien n’a été remplacé.
               *[other] Quelque chose sur { $computer } doit encore partir vers { $to_computer }. Pour que cela ne se perde pas, rien n’a été remplacé.
            }
           *[other] Quelque chose sur { $computer } doit encore partir vers « { $module } ». Pour que cela ne se perde pas, rien n’a été remplacé.
        }
    }
    .help = Vous ne perdez rien à attendre. Relancez la restauration une fois le transfert terminé.
update_required = { $computer ->
        [here] La sauvegarde vient d’une version de { -cortexkit } plus récente que celle de cet ordinateur, donc ces données ne peuvent pas encore être restaurées.
        [unnamed] La sauvegarde vient d’une version de { -cortexkit } plus récente que celle de l’ordinateur, donc ces données ne peuvent pas encore être restaurées.
       *[other] La sauvegarde vient d’une version de { -cortexkit } plus récente que celle de { $computer }, donc ces données ne peuvent pas encore être restaurées.
    }
    .help = Regardez s’il y a des mises à jour.
would_delete = { $computer ->
        [here] Des données de cette partie sur cet ordinateur seraient supprimées, et vous ne l’avez pas encore confirmé. Elles n’ont donc pas été supprimées.
        [unnamed] Des données de cette partie sur l’ordinateur seraient supprimées, et vous ne l’avez pas encore confirmé. Elles n’ont donc pas été supprimées.
       *[other] Des données de cette partie sur { $computer } seraient supprimées, et vous ne l’avez pas encore confirmé. Elles n’ont donc pas été supprimées.
    }
    .help = Regardez ce qui serait supprimé, et confirmez-le si plus rien de tout cela ne vous est utile.
