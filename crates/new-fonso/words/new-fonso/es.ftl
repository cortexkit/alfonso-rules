start = Nuevo Fonso…
start_detail = Elige un espacio de trabajo y un proyecto antes de contratar al Fonso
create = Crear
new_fonso = Nuevo Fonso
choose_folder = Elegir la carpeta del proyecto
pick = Elegir
back = Atrás
made_new = { $name } (nuevo)

pick_workspace = Elige un espacio de trabajo o escribe el nombre de uno nuevo
pick_project = Elige un proyecto o escribe el nombre de uno nuevo
pick_listed_workspace = Elige un espacio de trabajo
pick_listed_project = Elige un proyecto
which_workspace = { $project ->
    [unnamed] ¿En qué espacio de trabajo quieres poner este proyecto?
   *[other] ¿En qué espacio de trabajo quieres poner { $project }?
}
reading_workspaces = Cargando espacios de trabajo…
workspaces_unread = No se pueden cargar los espacios de trabajo ahora mismo.
reading_projects = Cargando proyectos…
projects_unread = No se pueden cargar los proyectos ahora mismo.

no_workspace = Sin espacio de trabajo
unnamed_workspace = Espacio de trabajo sin nombre
unnamed_project = Proyecto sin nombre
project_count = { $count ->
    [one] { NUMBER($count) } proyecto
    [many] { NUMBER($count) } de proyectos
   *[other] { NUMBER($count) } proyectos
}
fonso_count = { $count ->
    [one] { NUMBER($count) } Fonso
    [many] { NUMBER($count) } de Fonsos
   *[other] { NUMBER($count) } Fonsos
}
counts = { $projects } · { $fonsos }
known_by = { $names } · { $counts }
new_workspace = Nuevo espacio de trabajo…
type_name = Escribe el nombre
create_workspace = Crear el espacio de trabajo «{ $name }»
first_project_next = Después, crea el primer proyecto del espacio
first_project_is = { $project ->
    [unnamed] Este será su primer proyecto
   *[other] Primer proyecto: { $project }
}

no_project = Sin proyecto
no_project_detail = Para tareas fuera de un proyecto
no_project_search = ninguno
projects = Proyectos
other_projects = Otros proyectos
becomes_head = Sin responsable: el nuevo Fonso quedará a cargo
joins_head = { $head ->
    [unnamed] El nuevo Fonso dependerá del Fonso a cargo
   *[other] El nuevo Fonso dependerá de { $head }
}
in_workspace = { $workspace ->
    [missing] Sin espacio de trabajo
   *[other] En { $workspace }
}
in_workspace_becomes_head = { $workspace ->
    [missing] Sin espacio de trabajo · Sin responsable: el nuevo Fonso quedará a cargo
   *[other] En { $workspace } · Sin responsable: el nuevo Fonso quedará a cargo
}
in_workspace_joins_head = { $workspace ->
    [missing] { $head ->
        [unnamed] Sin espacio de trabajo · El nuevo Fonso dependerá del Fonso a cargo
       *[other] Sin espacio de trabajo · El nuevo Fonso dependerá de { $head }
    }
   *[other] { $head ->
        [unnamed] En { $workspace } · El nuevo Fonso dependerá del Fonso a cargo
       *[other] En { $workspace } · El nuevo Fonso dependerá de { $head }
    }
}
from_folder = Nuevo proyecto desde una carpeta…
opens_folder_picker = Abre el selector de carpetas
without_folder = Nuevo proyecto sin carpeta…
new_project = Nuevo proyecto…
create_project = Crear el proyecto «{ $name }»
without_folder_detail = Sin carpeta: para trabajos sin código ni archivos
workspace = Espacio de trabajo
workspace_head = { $workspace ->
    [unnamed] Fonso responsable del espacio de trabajo
   *[other] Fonso responsable del espacio de trabajo { $workspace }
}
leads = { $workspace ->
    [unnamed] Dirige todos los proyectos de este espacio de trabajo y depende de ti
   *[other] Dirige todos los proyectos de { $workspace } y depende de ti
}

another_computer = En otro equipo…
project_on_computer = Crea primero el proyecto en el equipo «{ $computer }»
project_on_other_computers = Crea primero el proyecto en otro de tus equipos
another_computer_search = servidor
