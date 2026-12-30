folders_approve = Genehmigen…

folders_approved = Genehmigt

folders_cant_verify = { $computer ->
    [unnamed] Es konnte nicht geprüft werden, ob das der richtige Ordner ist. Deshalb ist nicht bekannt, ob er auf dem Computer genehmigt ist.
   *[other] Es konnte nicht geprüft werden, ob das der richtige Ordner ist. Deshalb ist nicht bekannt, ob er auf { $computer } genehmigt ist.
}

folders_changed = Der Ordner hat sich geändert. Prüfe ihn noch einmal.

folders_checking = Wird geprüft…

folders_checking_one = Ordner wird geprüft…

folders_declined = Du hast den Ordner nicht genehmigt.

folders_no_check = { $computer } konnte dich nicht um deine Bestätigung bitten, deshalb wurde der Ordner dort nicht genehmigt.

folders_none = Keine Ordner.

folders_not_approved = { $computer ->
    [unnamed] Der Ordner ist auf dem Computer nicht genehmigt.
   *[other] Der Ordner ist auf { $computer } nicht genehmigt.
}

folders_not_confirmed = { $computer ->
    [unnamed] Es ist nicht bekannt, ob der Ordner auf dem Computer genehmigt ist.
   *[other] Es ist nicht bekannt, ob der Ordner auf { $computer } genehmigt ist.
}

folders_not_read = { $computer ->
    [unnamed] Die Ordner auf dem Computer konnten nicht gelesen werden.
   *[other] Die Ordner auf { $computer } konnten nicht gelesen werden.
}

folders_not_read_any = { $computer ->
    [unnamed] Die Ordner auf dem Computer konnten nicht gelesen werden. Deshalb ist nicht bekannt, welche genehmigt sind.
   *[other] Die Ordner auf { $computer } konnten nicht gelesen werden. Deshalb ist nicht bekannt, welche genehmigt sind.
}

folders_not_read_older = { $computer ->
    [unnamed] Die Ordner auf dem Computer konnten nicht gelesen werden. Was hier steht, ist deshalb vielleicht nicht mehr aktuell.
   *[other] Die Ordner auf { $computer } konnten nicht gelesen werden. Was hier steht, ist deshalb vielleicht nicht mehr aktuell.
}

folders_not_read_this = { $computer ->
    [unnamed] Die Ordner auf dem Computer konnten nicht gelesen werden. Deshalb ist nicht bekannt, ob dieser jetzt genehmigt ist.
   *[other] Die Ordner auf { $computer } konnten nicht gelesen werden. Deshalb ist nicht bekannt, ob dieser jetzt genehmigt ist.
}

folders_not_sent = { $computer ->
    [unnamed] Genehmigung kam nicht beim Computer an. Versuch es noch einmal.
   *[other] Genehmigung kam nicht bei { $computer } an. Versuch es noch einmal.
}

folders_not_shown = { $computer } hat es abgelehnt, die Ordner anzuzeigen.

folders_on_computer = { $computer ->
    [unnamed] Genehmige den Ordner auf dem Computer.
   *[other] Genehmige den Ordner auf { $computer }.
}

folders_project = Projektordner

folders_projects = Projekte

folders_reading = Ordner werden gelesen…

folders_refused = { $computer } hat es abgelehnt, deshalb wurde der Ordner dort nicht genehmigt.

folders_title = Ordnergenehmigungen

folders_too_old = { $computer ->
    [unnamed] Die Ordner auf dem Computer können hier noch nicht angezeigt werden. Aktualisiere dort CortexKit.
   *[other] Die Ordner auf { $computer } können hier noch nicht angezeigt werden. Aktualisiere dort CortexKit.
}

folders_unreadable = { $count ->
    [one] { $computer ->
        [unnamed] { NUMBER($count) } Ordner kann hier nicht angezeigt werden. Sieh ihn dir auf dem Computer an.
       *[other] { NUMBER($count) } Ordner kann hier nicht angezeigt werden. Sieh ihn dir auf { $computer } an.
    }
   *[other] { $computer ->
        [unnamed] { NUMBER($count) } Ordner können hier nicht angezeigt werden. Sieh sie dir auf dem Computer an.
       *[other] { NUMBER($count) } Ordner können hier nicht angezeigt werden. Sieh sie dir auf { $computer } an.
    }
}

folders_waiting = Wartet auf Bestätigung…

folders_warning = Genehmige nur Ordner, denen du vertraust. In einem genehmigten Ordner können Fonsos die Dateien lesen und ändern.

folders_workspace = Ordner des Arbeitsbereichs

folders_workspaces = Arbeitsbereiche

folders_yes = Genehmigen
