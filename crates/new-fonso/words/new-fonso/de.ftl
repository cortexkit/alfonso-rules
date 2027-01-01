start = Neuer Fonso…
start_detail = Arbeitsbereich und Projekt wählen, dann Fonso einstellen
create = Erstellen
new_fonso = Neuer Fonso
choose_folder = Projektordner wählen
pick = Auswählen
back = Zurück
made_new = { $name } (neu)

pick_workspace = Arbeitsbereich wählen oder einen neuen benennen
pick_project = Projekt wählen oder ein neues benennen
pick_listed_workspace = Wähle einen Arbeitsbereich
pick_listed_project = Wähle ein Projekt
which_workspace = { $project ->
    [unnamed] In welchen Arbeitsbereich soll dieses Projekt kommen?
   *[other] In welchen Arbeitsbereich soll { $project } kommen?
}
reading_workspaces = Arbeitsbereiche werden geladen…
workspaces_unread = Die Arbeitsbereiche können gerade nicht geladen werden.
reading_projects = Projekte werden geladen…
projects_unread = Die Projekte können gerade nicht geladen werden.

no_workspace = Ohne Arbeitsbereich
unnamed_workspace = Arbeitsbereich ohne Namen
unnamed_project = Projekt ohne Namen
project_count = { $count ->
    [one] { NUMBER($count) } Projekt
   *[other] { NUMBER($count) } Projekte
}
fonso_count = { $count ->
    [one] { NUMBER($count) } Fonso
   *[other] { NUMBER($count) } Fonsos
}
counts = { $projects } · { $fonsos }
known_by = { $names } · { $counts }
new_workspace = Neuer Arbeitsbereich…
type_name = Namen eingeben
create_workspace = Arbeitsbereich „{ $name }“ erstellen
first_project_next = Danach das erste Projekt darin erstellen
first_project_is = { $project ->
    [unnamed] Dieses Projekt wird das erste im Arbeitsbereich
   *[other] Erstes Projekt: { $project }
}

no_project = Ohne Projekt
no_project_detail = Für Aufgaben außerhalb von Projekten
no_project_search = kein keins
projects = Projekte
other_projects = Andere Projekte
becomes_head = Noch keine Leitung: Der neue Fonso übernimmt sie
joins_head = { $head ->
    [unnamed] Der neue Fonso berichtet an die bestehende Leitung
   *[other] Der neue Fonso berichtet an { $head }
}
in_workspace = { $workspace ->
    [missing] Ohne Arbeitsbereich
   *[other] In { $workspace }
}
in_workspace_becomes_head = { $workspace ->
    [missing] Ohne Arbeitsbereich · Noch keine Leitung: Der neue Fonso übernimmt sie
   *[other] In { $workspace } · Noch keine Leitung: Der neue Fonso übernimmt sie
}
in_workspace_joins_head = { $workspace ->
    [missing] { $head ->
        [unnamed] Ohne Arbeitsbereich · Der neue Fonso berichtet an die bestehende Leitung
       *[other] Ohne Arbeitsbereich · Der neue Fonso berichtet an { $head }
    }
   *[other] { $head ->
        [unnamed] In { $workspace } · Der neue Fonso berichtet an die bestehende Leitung
       *[other] In { $workspace } · Der neue Fonso berichtet an { $head }
    }
}
from_folder = Neues Projekt aus einem Ordner…
opens_folder_picker = Öffnet die Ordnerauswahl
without_folder = Neues Projekt ohne Ordner…
new_project = Neues Projekt…
create_project = Projekt „{ $name }“ erstellen
without_folder_detail = Kein Ordner: für Arbeit ohne Code und Dateien
workspace = Arbeitsbereich
workspace_head = { $workspace ->
    [unnamed] Leitung des Arbeitsbereichs
   *[other] Leitung des Arbeitsbereichs { $workspace }
}
leads = { $workspace ->
    [unnamed] Leitet alle Projekte in diesem Arbeitsbereich und berichtet an dich
   *[other] Leitet alle Projekte in { $workspace } und berichtet an dich
}

another_computer = Auf einem anderen Computer…
project_on_computer = Erstelle das Projekt zuerst auf dem Computer „{ $computer }“
project_on_other_computers = Erstelle das Projekt zuerst auf einem deiner anderen Computer
another_computer_search = Server
