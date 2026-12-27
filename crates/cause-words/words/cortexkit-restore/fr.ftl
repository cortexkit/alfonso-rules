folder_unreadable = Les données ont été récupérées depuis la sauvegarde, mais cette copie ne peut pas être lue. Rien n’a donc été remplacé.
    .help = Relancez la restauration de vos données. Elles seront alors récupérées à nouveau depuis la sauvegarde.
here_unreadable = { $computer ->
        [here] Il y a déjà des données sur cet ordinateur, mais elles ne peuvent pas être lues. Rien n’a donc été remplacé.
        [unnamed] Il y a déjà des données sur l’ordinateur, mais elles ne peuvent pas être lues. Rien n’a donc été remplacé.
       *[other] Il y a déjà des données sur { $computer }, mais elles ne peuvent pas être lues. Rien n’a donc été remplacé.
    }
    .help = Laissez { -cortexkit } se vérifier lui-même pour trouver le problème.
in_use = Les données sont encore utilisées, donc rien n’a été remplacé.
    .help = Réessayez dans un instant.
no_destination = { -cortexkit } ne sait pas où vont les données de la sauvegarde, donc rien n’a été remplacé. L’erreur vient de nous, pas de vous.
    .help = Envoyez un rapport de diagnostic pour que la cause puisse être trouvée.
no_room = Il n’y a pas assez d’espace libre sur le disque pour les données de la sauvegarde.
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
        [here] Quelque chose a changé sur cet ordinateur depuis que vous avez confirmé ce qui va être supprimé. Rien n’a donc été supprimé.
        [unnamed] Quelque chose a changé sur l’ordinateur depuis que vous avez confirmé ce qui va être supprimé. Rien n’a donc été supprimé.
       *[other] Quelque chose a changé sur { $computer } depuis que vous avez confirmé ce qui va être supprimé. Rien n’a donc été supprimé.
    }
    .help = Regardez ce qui serait supprimé maintenant, et confirmez-le encore une fois si rien de tout cela ne vous est utile.
run_unknown = { -cortexkit } ne trouve pas la restauration dont cette étape fait partie, donc rien n’a été remplacé. L’erreur vient de nous, pas de vous.
    .help = Envoyez un rapport de diagnostic pour que la cause puisse être trouvée.
undelivered = { $computer ->
        [here] Quelque chose sur cet ordinateur doit encore partir vers une autre partie de { -cortexkit } ou vers un autre ordinateur. Pour que cela ne se perde pas, rien n’a été remplacé.
        [unnamed] Quelque chose sur l’ordinateur doit encore partir vers une autre partie de { -cortexkit } ou vers un autre ordinateur. Pour que cela ne se perde pas, rien n’a été remplacé.
       *[other] Quelque chose sur { $computer } doit encore partir vers une autre partie de { -cortexkit } ou vers un autre ordinateur. Pour que cela ne se perde pas, rien n’a été remplacé.
    }
    .help = Attendez que ce soit arrivé, puis réessayez.
update_required = { $computer ->
        [here] La sauvegarde vient d’une version de { -cortexkit } plus récente que celle de cet ordinateur, donc ces données ne peuvent pas encore être restaurées.
        [unnamed] La sauvegarde vient d’une version de { -cortexkit } plus récente que celle de l’ordinateur, donc ces données ne peuvent pas encore être restaurées.
       *[other] La sauvegarde vient d’une version de { -cortexkit } plus récente que celle de { $computer }, donc ces données ne peuvent pas encore être restaurées.
    }
    .help = Regardez s’il y a des mises à jour.
would_delete = { $computer ->
        [here] Des données sur cet ordinateur seraient supprimées, et vous ne l’avez pas encore confirmé. Rien n’a donc été supprimé.
        [unnamed] Des données sur l’ordinateur seraient supprimées, et vous ne l’avez pas encore confirmé. Rien n’a donc été supprimé.
       *[other] Des données sur { $computer } seraient supprimées, et vous ne l’avez pas encore confirmé. Rien n’a donc été supprimé.
    }
    .help = Regardez ce qui serait supprimé, et confirmez-le si plus rien de tout cela ne vous est utile.
