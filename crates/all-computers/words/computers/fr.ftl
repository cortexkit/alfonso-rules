healthy = Tout va bien
need_attention = { $count ->
    [one] { NUMBER($count) } demande votre attention
   *[other] { NUMBER($count) } demandent votre attention
}
off_as_of = Hors ligne · Depuis : { $at }
off = Hors ligne
too_old = CortexKit est trop ancien pour afficher ses parties ici.
refused = Les parties ne sont pas partagées avec cet appareil.
with = Avec { $parts }
missing = –
version_unknown = Inconnue
unnamed_computer = Ordinateur sans nom

parts_need_attention = { $count ->
    [one] { NUMBER($count) } partie demande votre attention
    [many] { NUMBER($count) } de parties demandent votre attention
   *[other] { NUMBER($count) } parties demandent votre attention
}
older_than_on = { $computer ->
    [unnamed] { $count ->
        [one] { NUMBER($count) } partie moins à jour que sur un autre ordinateur
        [many] { NUMBER($count) } de parties moins à jour que sur un autre ordinateur
       *[other] { NUMBER($count) } parties moins à jour que sur un autre ordinateur
    }
   *[other] { $count ->
        [one] { NUMBER($count) } partie moins à jour que sur { $computer }
        [many] { NUMBER($count) } de parties moins à jour que sur { $computer }
       *[other] { NUMBER($count) } parties moins à jour que sur { $computer }
    }
}
older_than_on_others = { $count ->
    [one] { NUMBER($count) } partie moins à jour que sur vos autres ordinateurs
    [many] { NUMBER($count) } de parties moins à jour que sur vos autres ordinateurs
   *[other] { NUMBER($count) } parties moins à jour que sur vos autres ordinateurs
}
version_and_newest = { $version }, dernière version : { $newest }
not_running = Cette partie est à l’arrêt.

from_to = { $from } → { $to }
only_to = { $to }
others_first = { $computer ->
    [unnamed] Un ordinateur sans nom a la version { $version }
   *[other] { $computer } a la version { $version }
}
others_next = { $computer ->
    [unnamed] { $before } ; un ordinateur sans nom, la { $version }
   *[other] { $before } ; { $computer }, la { $version }
}
others_end = { $before }.
comes_with = Sort en même temps que { $part }.
older_notes_missing = Notes des versions antérieures indisponibles.
updates = { $count ->
    [one] { NUMBER($count) } mise à jour
    [many] { NUMBER($count) } de mises à jour
   *[other] { NUMBER($count) } mises à jour
}
up_to_date = À jour
off_updates = { $count ->
    [one] Hors ligne. { NUMBER($count) } mise à jour en attente avant la déconnexion
    [many] Hors ligne. { NUMBER($count) } de mises à jour en attente avant la déconnexion
   *[other] Hors ligne. { NUMBER($count) } mises à jour en attente avant la déconnexion
}
updates_unknown = On ne sait pas si des mises à jour sont disponibles.
switched_off = { $computer ->
    [unnamed] Les mises à jour depuis cet appareil sont désactivées sur l’ordinateur.
   *[other] Les mises à jour depuis cet appareil sont désactivées sur { $computer }.
}
doesnt_count = { $computer ->
    [unnamed] L’ordinateur ne tient pas encore compte de ce que vous confirmez ici.
   *[other] { $computer } ne tient pas encore compte de ce que vous confirmez ici.
}
asks_there = L’ordinateur affiche « Confirmez que c’est vous » sur son écran. Lancez-y la mise à jour.
no_room = Son disque n’a pas assez de place pour la sauvegarde avant la mise à jour.
unfinished = Terminez d’abord sur cet ordinateur la mise à jour précédente ou l’installation avec Setup.
not_checked = Il n’a pas encore fini de chercher des mises à jour.
clocks_differ = L’heure de l’ordinateur et celle de cet appareil diffèrent trop. Vérifiez l’heure sur les deux.
start_there = La mise à jour n’a pas pu être lancée depuis cet appareil. Lancez-la directement sur l’ordinateur.
not_from_here = Impossible pour le moment de mettre cet ordinateur à jour depuis cet appareil.

updating = Mise à jour…
downloading = Téléchargement, { $percent } %
downloading_some = Téléchargement…
backing_up = Sauvegarde…
installing = Installation…
restarting = Redémarrage…
checking = Vérification…

updates_heading = Mises à jour
your_computers = Vos ordinateurs
whats_new = Nouveautés
older_heading = Moins à jour que sur un autre ordinateur
other_parts = Autres parties
needs_attention_heading = À vérifier
for_computers = Pour { $computers }
for_count = { $count ->
    [one] Pour { NUMBER($count) } ordinateur
    [many] Pour { NUMBER($count) } d’ordinateurs
   *[other] Pour { NUMBER($count) } ordinateurs
}
on_computer = { $computer ->
    [unnamed] sur un ordinateur sans nom
   *[other] sur { $computer }
}

update_all = Mettre à jour tous les ordinateurs…
update_all_title = Mettre à jour tous les ordinateurs ?
open_one = { $computer ->
    [unnamed] Mettre à jour l’ordinateur…
   *[other] Mettre à jour { $computer }…
}
open_one_title = { $computer ->
    [unnamed] Mettre à jour l’ordinateur ?
   *[other] Mettre à jour { $computer } ?
}
what_happens_on_one = { $computer ->
    [unnamed] Sur l’ordinateur, les Fonsos s’arrêtent environ une minute, puis reprennent d’eux-mêmes.
   *[other] Sur { $computer }, les Fonsos s’arrêtent environ une minute, puis reprennent d’eux-mêmes.
}
what_happens = Sur chaque ordinateur, les Fonsos s’arrêtent environ une minute, puis reprennent d’eux-mêmes.
what_happens_in_turn = Sur chaque ordinateur, les Fonsos s’arrêtent environ une minute, puis reprennent d’eux-mêmes. Les ordinateurs sont mis à jour l’un après l’autre.
what_happens_here_last = { $computer ->
    [unnamed] Sur chaque ordinateur, les Fonsos s’arrêtent environ une minute, puis reprennent d’eux-mêmes. La mise à jour de cet ordinateur passe en dernier, car elle fait redémarrer Alfonso.
   *[other] Sur chaque ordinateur, les Fonsos s’arrêtent environ une minute, puis reprennent d’eux-mêmes. La mise à jour sur { $computer } passe en dernier, car elle fait redémarrer Alfonso.
}
update_some = { $count ->
    [one] Mettre à jour { NUMBER($count) } ordinateur
    [many] Mettre à jour { NUMBER($count) } d’ordinateurs
   *[other] Mettre à jour { NUMBER($count) } ordinateurs
}
update_one = { $computer ->
    [unnamed] Mettre à jour l’ordinateur
   *[other] Mettre à jour { $computer }
}
updating_computers = Mise à jour de vos ordinateurs
may_close_window = Vous pouvez fermer cette fenêtre. Les mises à jour continuent.
may_close_app = Vous pouvez fermer Alfonso. Rouvrez l’app pour mettre à jour l’ordinateur suivant.
stop_after = { $computer ->
    [unnamed] Arrêter après cet ordinateur
   *[other] Arrêter après { $computer }
}
stops_after = { $computer ->
    [unnamed] La mise à jour de cet ordinateur se termine d’abord.
   *[other] La mise à jour sur { $computer } se termine d’abord.
} { $count ->
    [one] L’autre ordinateur reste tel quel.
   *[other] Les autres restent tels quels.
}

waits_for = { $computer ->
    [unnamed] Attend un autre ordinateur
   *[other] Attend { $computer }
}
starting = Démarrage…
away_since = { $computer ->
    [unnamed] L’ordinateur est toujours hors ligne. Depuis : { $at }.
   *[other] { $computer } est toujours hors ligne. Depuis : { $at }.
}
away = { $computer ->
    [unnamed] L’ordinateur n’est pas encore revenu en ligne.
   *[other] { $computer } n’est pas encore revenu en ligne.
}
updated = Mise à jour terminée
updated_not_running = { $count ->
    [one] Mise à jour terminée, mais { $parts } est à l’arrêt sur cet ordinateur.
   *[other] Mise à jour terminée, mais { $parts } sont à l’arrêt sur cet ordinateur.
}
updated_need_attention = { $count ->
    [one] Mise à jour terminée, mais { $parts } demande votre attention.
   *[other] Mise à jour terminée, mais { $parts } demandent votre attention.
}
nothing_changed = La mise à jour a échoué. Rien n’a changé sur cet ordinateur.
not_finished = Mise à jour inachevée. Vérifiez sur l’ordinateur concerné.
not_finished_yet = Pas encore terminé. Relancez la mise à jour.
off_now = Hors ligne. Mettez-le à jour quand il sera de nouveau en ligne.
busy = Une autre mise à jour est en cours sur cet ordinateur.
asks_first = Vous devez aussi autoriser cet appareil sur cet ordinateur.
allow_there = { $computer ->
    [unnamed] Autorisez d’abord cet appareil sur l’ordinateur. La question s’y affiche maintenant.
   *[other] Autorisez d’abord cet appareil sur { $computer }. La question s’y affiche maintenant.
}
doesnt_start = { $computer ->
    [unnamed] L’ordinateur n’a pas encore lancé sa mise à jour.
   *[other] { $computer } n’a pas encore lancé sa mise à jour.
}
not_started = Mise à jour non lancée.

but_not_running = { $computer ->
    [unnamed] { $count ->
        [one] La mise à jour de l’ordinateur est terminée, mais { $parts } y est à l’arrêt.
       *[other] La mise à jour de l’ordinateur est terminée, mais { $parts } y sont à l’arrêt.
    }
   *[other] { $count ->
        [one] La mise à jour est terminée sur { $computer }, mais { $parts } y est à l’arrêt.
       *[other] La mise à jour est terminée sur { $computer }, mais { $parts } y sont à l’arrêt.
    }
}
but_need_attention = { $computer ->
    [unnamed] { $count ->
        [one] La mise à jour de l’ordinateur est terminée, mais { $parts } y demande votre attention.
       *[other] La mise à jour de l’ordinateur est terminée, mais { $parts } y demandent votre attention.
    }
   *[other] { $count ->
        [one] La mise à jour est terminée sur { $computer }, mais { $parts } y demande votre attention.
       *[other] La mise à jour est terminée sur { $computer }, mais { $parts } y demandent votre attention.
    }
}
didnt_finish = { $computer ->
    [unnamed] La mise à jour de l’ordinateur ne s’est pas terminée.
   *[other] La mise à jour ne s’est pas terminée sur { $computer }.
}
all_the_same = { $computer ->
    [unnamed] { $before } Mettre à jour l’ordinateur suivant malgré tout ?
   *[other] { $before } Mettre à jour { $computer } malgré tout ?
}

again_too_late = Votre confirmation a expiré. Confirmez à nouveau pour { $computers }.
again_too_late_count = { $count ->
    [one] Votre confirmation a expiré. Confirmez à nouveau pour { NUMBER($count) } ordinateur.
    [many] Votre confirmation a expiré. Confirmez à nouveau pour { NUMBER($count) } d’ordinateurs.
   *[other] Votre confirmation a expiré. Confirmez à nouveau pour { NUMBER($count) } ordinateurs.
}
again_changed = Les mises à jour ne sont plus les mêmes. Confirmez à nouveau pour { $computers }.
again_changed_count = { $count ->
    [one] Les mises à jour ne sont plus les mêmes. Confirmez à nouveau pour { NUMBER($count) } ordinateur.
    [many] Les mises à jour ne sont plus les mêmes. Confirmez à nouveau pour { NUMBER($count) } d’ordinateurs.
   *[other] Les mises à jour ne sont plus les mêmes. Confirmez à nouveau pour { NUMBER($count) } ordinateurs.
}
again = Confirmez à nouveau pour { $computers }.
again_count = { $count ->
    [one] Confirmez à nouveau pour { NUMBER($count) } ordinateur.
    [many] Confirmez à nouveau pour { NUMBER($count) } d’ordinateurs.
   *[other] Confirmez à nouveau pour { NUMBER($count) } ordinateurs.
}

refused_changed = { $computer ->
    [unnamed] Les mises à jour disponibles sur l’ordinateur ont changé. Consultez-les et confirmez à nouveau.
   *[other] Les mises à jour disponibles sur { $computer } ont changé. Consultez-les et confirmez à nouveau.
}
refused_too_late = Votre confirmation a expiré. Confirmez à nouveau.
refused_clocks = { $computer ->
    [unnamed] L’heure de cet appareil et celle de l’ordinateur sont trop différentes. Vérifiez l’heure sur les deux, puis confirmez à nouveau.
   *[other] L’heure de cet appareil et celle de { $computer } sont trop différentes. Vérifiez l’heure sur les deux, puis confirmez à nouveau.
}
refused_not_kept = { $computer ->
    [unnamed] L’ordinateur n’a plus votre confirmation. Confirmez à nouveau.
   *[other] { $computer } n’a plus votre confirmation. Confirmez à nouveau.
}
refused_not_valid = { $computer ->
    [unnamed] Votre confirmation n’a pas pu être acceptée sur l’ordinateur. La mise à jour n’a donc pas eu lieu.
   *[other] Votre confirmation n’a pas pu être acceptée sur { $computer }. La mise à jour n’a donc pas eu lieu.
}
rests_on = { $computer ->
        [unnamed] Ne travaille pas pour l’instant
       *[other] Ne travaille pas pour l’instant sur { $computer }
    }
rests_removed = { $computer ->
        [unnamed] Ce Fonso ne travaille pas pour l’instant sur l’ordinateur qui a été retiré de votre compte.
       *[other] Ce Fonso ne travaille pas pour l’instant sur { $computer }, car cet ordinateur a été retiré de votre compte.
    }
rests_open_there = Pour qu’il travaille de nouveau, ouvrez « Ordinateurs » dans Alfonso sur cet ordinateur.
rests_for_now = { $computer ->
        [unnamed] Ce Fonso ne travaille pas pour l’instant.
       *[other] Ce Fonso ne travaille pas pour l’instant sur { $computer }.
    }
removed_here = Cet ordinateur a été retiré de votre compte
rest_here_one = { $fonso ->
        [unnamed] Le Fonso de cet ordinateur travaille peut-être déjà sur un autre et ne travaille donc pas ici pour l’instant. Ses automatisations ne s’exécutent pas non plus ici. Les messages qui lui sont destinés restent en attente. Ajoutez de nouveau cet ordinateur, et tout reprendra de soi-même.
       *[other] { $fonso } travaille peut-être déjà sur un autre ordinateur et ne travaille donc pas ici pour l’instant. Ses automatisations ne s’exécutent pas non plus ici. Les messages qui lui sont destinés restent en attente. Ajoutez de nouveau cet ordinateur, et tout reprendra de soi-même.
    }
rest_here_several = Les { $count } Fonsos de cet ordinateur travaillent peut-être déjà sur un autre et ne travaillent donc pas ici pour l’instant. Leurs automatisations ne s’exécutent pas non plus ici. Les messages qui leur sont destinés restent en attente. Ajoutez de nouveau cet ordinateur, et tout reprendra de soi-même.
add_again = Ajouter cet ordinateur…
let_one_work = Laisser travailler ici
let_several_work = Laisser travailler ici
only_if_one = N’autorisez ce Fonso à travailler ici que s’il n’est sur aucun autre ordinateur. S’il travaille déjà sur un autre ordinateur, le même Fonso travaillerait sur les deux à la fois.
only_if_several = N’autorisez les Fonsos à travailler ici que si aucun n’est sur un autre ordinateur. Tout Fonso qui travaille déjà sur un autre ordinateur travaillerait sur les deux à la fois.
rests_here = Ne travaille pas ici pour l’instant
rests_here_because = Ne travaille pas ici pour l’instant, car cet ordinateur a été retiré de votre compte.
rests_here_in_chat = { $fonso ->
        [unnamed] Ce Fonso ne travaille pas ici pour l’instant, car cet ordinateur a été retiré de votre compte. Vos messages attendent.
       *[other] { $fonso } ne travaille pas ici pour l’instant, car cet ordinateur a été retiré de votre compte. Vos messages attendent.
    }
open_computers = Ouvrir « Ordinateurs »
waits_while_resting = { $fonso ->
        [unnamed] En attente. Ce Fonso ne travaille pas ici pour l’instant.
       *[other] En attente. { $fonso } ne travaille pas ici pour l’instant.
    }
