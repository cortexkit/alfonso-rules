workspace = Arbeitsbereich
change = Ändern
no_workspace = Ohne Arbeitsbereich
unnamed_workspace = Arbeitsbereich ohne Namen
choose = { $computer ->
    [here] { $project ->
        [unnamed] Auf diesem Computer. Wähle, wohin dieses Projekt gehört.
       *[other] Auf diesem Computer. Wähle, wohin { $project } gehört.
    }
    [unnamed] { $project ->
        [unnamed] Auf dem Computer. Wähle, wohin dieses Projekt gehört.
       *[other] Auf dem Computer. Wähle, wohin { $project } gehört.
    }
   *[other] { $project ->
        [unnamed] Auf { $computer }. Wähle, wohin dieses Projekt gehört.
       *[other] Auf { $computer }. Wähle, wohin { $project } gehört.
    }
}
project_count = { $count ->
    [one] { NUMBER($count) } Projekt
   *[other] { NUMBER($count) } Projekte
}
known_by = { $count }: { $names }
known_by_more = { $count }: { $names }, …

title = { $project ->
    [unnamed] { $workspace ->
        [unnamed] Dieses Projekt in diesen Arbeitsbereich verschieben?
       *[other] Dieses Projekt in den Arbeitsbereich { $workspace } verschieben?
    }
   *[other] { $workspace ->
        [unnamed] { $project } in diesen Arbeitsbereich verschieben?
       *[other] { $project } in den Arbeitsbereich { $workspace } verschieben?
    }
}
stays = Das Projekt behält seine Ordner und seine eigenen Gedächtniseinträge.
comes_along = { $count ->
    [one] { $fonsos } kommt mit. Das Projekt behält seine Ordner und seine eigenen Gedächtniseinträge.
   *[other] { $fonsos } kommen mit. Das Projekt behält seine Ordner und seine eigenen Gedächtniseinträge.
}
some_come_along = { $count ->
    [one] { NUMBER($count) } Fonso kommt mit. Das Projekt behält seine Ordner und seine eigenen Gedächtniseinträge.
   *[other] { NUMBER($count) } Fonsos kommen mit. Das Projekt behält seine Ordner und seine eigenen Gedächtniseinträge.
}
shares = { $from ->
    [unnamed] { $to ->
        [unnamed] Die gemeinsamen Regeln und Gedächtniseinträge des bisherigen Arbeitsbereichs bleiben dort. Von da an gelten die des neuen.
       *[other] Die gemeinsamen Regeln und Gedächtniseinträge des bisherigen Arbeitsbereichs bleiben dort. Von da an gelten die von { $to }.
    }
   *[other] { $to ->
        [unnamed] Die gemeinsamen Regeln und Gedächtniseinträge von { $from } bleiben dort. Von da an gelten die des neuen Arbeitsbereichs.
       *[other] Die gemeinsamen Regeln und Gedächtniseinträge von { $from } bleiben dort. Von da an gelten die von { $to }.
    }
}
shares_first = { $to ->
    [unnamed] Von da an gelten die gemeinsamen Regeln und Gedächtniseinträge des neuen Arbeitsbereichs.
   *[other] Von da an gelten die gemeinsamen Regeln und Gedächtniseinträge von { $to }.
}
ends = { $workspace ->
    [missing] { $fonso } berichtet an { $supervisor }. Mit dem Verschieben endet dieses Verhältnis. Danach berichtet { $fonso } an dich.
   *[other] { $fonso } berichtet an { $supervisor } aus dem Arbeitsbereich { $workspace }. Mit dem Verschieben endet dieses Verhältnis. Danach berichtet { $fonso } an dich.
}
more_end = { $count ->
    [one] { NUMBER($count) } weiterer Fonso berichtet an jemanden, der nicht mitkommt. Auch dieses Verhältnis endet. Danach berichtet dieser Fonso an dich.
   *[other] { NUMBER($count) } weitere Fonsos berichten an jemanden, der nicht mitkommt. Auch diese Verhältnisse enden. Danach berichten diese Fonsos an dich.
}
some_end = { $count ->
    [one] { NUMBER($count) } Fonso berichtet an jemanden, der nicht mitkommt. Mit dem Verschieben endet dieses Verhältnis. Danach berichtet dieser Fonso an dich.
   *[other] { NUMBER($count) } Fonsos berichten an jemanden, der nicht mitkommt. Mit dem Verschieben enden diese Verhältnisse. Danach berichten diese Fonsos an dich.
}
move_now = Verschieben
cancel = Abbrechen
close = Schließen
try_again = Erneut versuchen

changed = Inzwischen hat sich etwas geändert. Sieh es dir noch einmal an.
unread = Gerade lässt sich nicht anzeigen, was sich durch das Verschieben ändern würde.
cant_agree = Deine Computer können sich darüber gerade nicht einigen. Es wurde nichts verschoben. Versuch es gleich noch einmal.
gone = Dieses Projekt gibt es nicht mehr.
workspace_gone = Diesen Arbeitsbereich gibt es nicht mehr. Wähle einen anderen aus.
not_permitted = { $computer ->
    [here] Dieses Gerät darf auf diesem Computer keine Projekte verschieben.
    [unnamed] Dieses Gerät darf auf dem Computer keine Projekte verschieben.
   *[other] Dieses Gerät darf auf { $computer } keine Projekte verschieben.
}
not_moved = Das Projekt konnte nicht verschoben werden.
not_known = Es ist noch nicht bekannt, ob das Projekt verschoben wurde.
