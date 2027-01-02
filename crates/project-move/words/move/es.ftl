workspace = Espacio de trabajo
change = Cambiar
no_workspace = Sin espacio de trabajo
unnamed_workspace = Espacio de trabajo sin nombre
choose = { $computer ->
    [here] { $project ->
        [unnamed] En este equipo. Elige a qué espacio de trabajo irá este proyecto.
       *[other] En este equipo. Elige a qué espacio de trabajo irá { $project }.
    }
    [unnamed] { $project ->
        [unnamed] En ese equipo. Elige a qué espacio de trabajo irá este proyecto.
       *[other] En ese equipo. Elige a qué espacio de trabajo irá { $project }.
    }
   *[other] { $project ->
        [unnamed] En { $computer }. Elige a qué espacio de trabajo irá este proyecto.
       *[other] En { $computer }. Elige a qué espacio de trabajo irá { $project }.
    }
}
project_count = { $count ->
    [one] { NUMBER($count) } proyecto
    [many] { NUMBER($count) } de proyectos
   *[other] { NUMBER($count) } proyectos
}
known_by = { $count }: { $names }
known_by_more = { $count }: { $names }, …

title = { $project ->
    [unnamed] { $workspace ->
        [unnamed] ¿Mover este proyecto a este espacio de trabajo?
       *[other] ¿Mover este proyecto a { $workspace }?
    }
   *[other] { $workspace ->
        [unnamed] ¿Mover { $project } a este espacio de trabajo?
       *[other] ¿Mover { $project } a { $workspace }?
    }
}
stays = El proyecto conserva sus carpetas y sus propios recuerdos.
comes_along = { $count ->
    [one] { $fonsos } va con el proyecto. El proyecto conserva sus carpetas y sus propios recuerdos.
   *[other] { $fonsos } van con el proyecto. El proyecto conserva sus carpetas y sus propios recuerdos.
}
some_come_along = { $count ->
    [one] { NUMBER($count) } Fonso va con el proyecto. El proyecto conserva sus carpetas y sus propios recuerdos.
    [many] { NUMBER($count) } de Fonsos van con el proyecto. El proyecto conserva sus carpetas y sus propios recuerdos.
   *[other] { NUMBER($count) } Fonsos van con el proyecto. El proyecto conserva sus carpetas y sus propios recuerdos.
}
shares = { $from ->
    [unnamed] { $to ->
        [unnamed] Las reglas y los recuerdos compartidos del espacio de trabajo anterior se quedan allí. Tras el cambio, el proyecto usará las reglas y los recuerdos compartidos del nuevo espacio de trabajo.
       *[other] Las reglas y los recuerdos compartidos del espacio de trabajo anterior se quedan allí. Tras el cambio, el proyecto usará las reglas y los recuerdos compartidos de { $to }.
    }
   *[other] { $to ->
        [unnamed] Las reglas y los recuerdos compartidos de { $from } se quedan allí. Tras el cambio, el proyecto usará las reglas y los recuerdos compartidos del nuevo espacio de trabajo.
       *[other] Las reglas y los recuerdos compartidos de { $from } se quedan allí. Tras el cambio, el proyecto usará las reglas y los recuerdos compartidos de { $to }.
    }
}
shares_first = { $to ->
    [unnamed] Tras el cambio, el proyecto usará las reglas y los recuerdos compartidos del nuevo espacio de trabajo.
   *[other] Tras el cambio, el proyecto usará las reglas y los recuerdos compartidos de { $to }.
}
ends = { $workspace ->
    [missing] { $fonso } depende de { $supervisor }. Ese vínculo termina al mover el proyecto. A partir de entonces, { $fonso } dependerá de ti.
   *[other] { $fonso } depende de { $supervisor }, que está en el espacio de trabajo { $workspace }. Ese vínculo termina al mover el proyecto. A partir de entonces, { $fonso } dependerá de ti.
}
more_end = { $count ->
    [one] { NUMBER($count) } Fonso más depende de alguien que no va con el proyecto. Ese vínculo también termina. A partir de entonces, ese Fonso dependerá de ti.
    [many] { NUMBER($count) } de Fonsos más dependen de alguien que no va con el proyecto. Esos vínculos también terminan. A partir de entonces, esos Fonsos dependerán de ti.
   *[other] { NUMBER($count) } Fonsos más dependen de alguien que no va con el proyecto. Esos vínculos también terminan. A partir de entonces, esos Fonsos dependerán de ti.
}
some_end = { $count ->
    [one] { NUMBER($count) } Fonso depende de alguien que no va con el proyecto. Ese vínculo termina al mover el proyecto. A partir de entonces, ese Fonso dependerá de ti.
    [many] { NUMBER($count) } de Fonsos dependen de alguien que no va con el proyecto. Esos vínculos terminan al mover el proyecto. A partir de entonces, esos Fonsos dependerán de ti.
   *[other] { NUMBER($count) } Fonsos dependen de alguien que no va con el proyecto. Esos vínculos terminan al mover el proyecto. A partir de entonces, esos Fonsos dependerán de ti.
}
move_now = Mover
cancel = Cancelar
close = Cerrar
try_again = Reintentar

changed = Algo ha cambiado mientras tanto. Vuelve a mirarlo.
unread = Ahora mismo no se puede ver qué cambiaría al mover el proyecto.
cant_agree = Tus equipos no pueden ponerse de acuerdo ahora mismo. No se ha movido nada. Vuelve a intentarlo dentro de un momento.
gone = Este proyecto ya no existe.
workspace_gone = Este espacio de trabajo ya no existe. Elige otro.
not_permitted = { $computer ->
    [here] Este dispositivo no tiene permiso para mover proyectos en este equipo.
    [unnamed] Este dispositivo no tiene permiso para mover proyectos en ese equipo.
   *[other] Este dispositivo no tiene permiso para mover proyectos en { $computer }.
}
not_moved = No se ha podido mover el proyecto.
not_known = Todavía no se sabe si el proyecto se ha movido.
