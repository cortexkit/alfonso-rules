folders_approve = Aprobar…

folders_approved = Aprobada

folders_cant_verify = { $computer ->
    [unnamed] No se puede verificar esta carpeta, así que no se sabe si está aprobada en el equipo.
   *[other] No se puede verificar esta carpeta, así que no se sabe si está aprobada en { $computer }.
}

folders_changed = La carpeta cambió. Compruébala de nuevo.

folders_checking = Comprobando…

folders_checking_one = Comprobando la carpeta…

folders_declined = No la aprobaste.

folders_no_check = { $computer } no pudo pedirte que lo confirmaras, así que la carpeta no se aprobó allí.

folders_none = No hay carpetas.

folders_not_approved = { $computer ->
    [unnamed] La carpeta no está aprobada en el equipo.
   *[other] La carpeta no está aprobada en { $computer }.
}

folders_not_confirmed = { $computer ->
    [unnamed] No se sabe si la carpeta está aprobada en el equipo.
   *[other] No se sabe si la carpeta está aprobada en { $computer }.
}

folders_not_read = { $computer ->
    [unnamed] No se pudieron leer las carpetas del equipo.
   *[other] No se pudieron leer las carpetas de { $computer }.
}

folders_not_read_any = { $computer ->
    [unnamed] No se pudieron leer las carpetas del equipo, así que no se sabe cuáles están aprobadas.
   *[other] No se pudieron leer las carpetas de { $computer }, así que no se sabe cuáles están aprobadas.
}

folders_not_read_older = { $computer ->
    [unnamed] No se pudieron leer las carpetas del equipo, así que lo que se muestra aquí puede estar desactualizado.
   *[other] No se pudieron leer las carpetas de { $computer }, así que lo que se muestra aquí puede estar desactualizado.
}

folders_not_read_this = { $computer ->
    [unnamed] No se pudieron leer las carpetas del equipo, así que no se sabe si esta ya está aprobada.
   *[other] No se pudieron leer las carpetas de { $computer }, así que no se sabe si esta ya está aprobada.
}

folders_not_sent = { $computer ->
    [unnamed] Esto no llegó al equipo. Inténtalo de nuevo.
   *[other] Esto no llegó a { $computer }. Inténtalo de nuevo.
}

folders_not_shown = { $computer } no permitió mostrar sus carpetas.

folders_on_computer = { $computer ->
    [unnamed] Apruébala en el equipo.
   *[other] Apruébala en { $computer }.
}

folders_project = Carpeta del proyecto

folders_projects = Proyectos

folders_reading = Leyendo carpetas…

folders_refused = { $computer } rechazó la aprobación, así que la carpeta no se aprobó allí.

folders_title = Aprobaciones de carpetas

folders_too_old = { $computer } todavía no puede mostrar sus carpetas aquí. Actualiza CortexKit en ese equipo.

folders_unreadable = { $count ->
    [one] { $computer ->
        [unnamed] { NUMBER($count) } carpeta no se puede mostrar aquí. Mírala en el equipo.
       *[other] { NUMBER($count) } carpeta no se puede mostrar aquí. Mírala en { $computer }.
    }
    [many] { $computer ->
        [unnamed] { NUMBER($count) } de carpetas no se pueden mostrar aquí. Míralas en el equipo.
       *[other] { NUMBER($count) } de carpetas no se pueden mostrar aquí. Míralas en { $computer }.
    }
   *[other] { $computer ->
        [unnamed] { NUMBER($count) } carpetas no se pueden mostrar aquí. Míralas en el equipo.
       *[other] { NUMBER($count) } carpetas no se pueden mostrar aquí. Míralas en { $computer }.
    }
}

folders_waiting = Esperando la confirmación…

folders_warning = Aprueba solo carpetas en las que confíes. Los Fonsos pueden leer y modificar los archivos de una carpeta aprobada.

folders_workspace = Carpeta del espacio de trabajo

folders_workspaces = Espacios de trabajo

folders_yes = Aprobar
