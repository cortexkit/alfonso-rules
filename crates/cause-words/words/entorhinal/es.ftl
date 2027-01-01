agent_coordination_not_running = Espera a que se inicie «Coordinación de agentes»
    .help = Después, vuelve a seleccionar la nueva carpeta del proyecto.

agent_coordination_too_old = Actualiza primero «Coordinación de agentes»
    .help = Después, vuelve a seleccionar la nueva carpeta del proyecto.

agents_and_projects_too_old = Actualiza primero «Fonsos y proyectos»
    .help = Después, vuelve a seleccionar la nueva carpeta del proyecto.

fonsos_not_taken_over = Traspasar los Fonsos de la copia de seguridad
    .help = La copia de seguridad no indica de qué equipo es, así que los Fonsos no se traspasaron automáticamente. Puedes hacerlo en «Equipos».

connect_first = { $computer ->
        [missing] Conecta primero el equipo con otro de tus equipos
       *[other] Conecta primero el equipo con { $computer }
    }
    .help = { $computer ->
        [missing] El equipo perdido compartía sus Fonsos con otros equipos tuyos. Conecta el equipo donde vas a restaurar la copia con uno de ellos y vuelve a iniciar la restauración.
       *[other] El equipo perdido compartía sus Fonsos con otros equipos tuyos. Conecta el equipo donde vas a restaurar la copia con { $computer } y vuelve a iniciar la restauración.
    }
other_group = Esta copia de seguridad no se puede restaurar en un equipo que ya forma parte de un grupo con otros equipos.
    .help = Restáurala en un equipo que no esté agrupado con ningún otro.
fonsos_waiting_for_fleet = Espera a que se pueda conectar con tu equipo principal
    .help = Entonces los Fonsos del equipo perdido volverán por sí solos. Si el equipo principal está apagado, enciéndelo.
projects_need_folder = { $projects ->
        [one] Elige una carpeta para el proyecto { $projects }
       *[other] Elige carpetas para los proyectos { $projects }
    }
    .help = { $projects ->
        [one] { $computer ->
                [here] Su carpeta estaba en el equipo perdido. Elige dónde están los archivos del proyecto en este equipo. Si aún no están ahí, primero recupéralos de donde los guardas.
                [unnamed] Su carpeta estaba en el equipo perdido. Elige dónde están los archivos del proyecto en el equipo donde se restauró la copia. Si aún no están ahí, primero recupéralos de donde los guardas.
               *[other] Su carpeta estaba en el equipo perdido. Elige dónde están los archivos del proyecto en { $computer }. Si aún no están ahí, primero recupéralos de donde los guardas.
            }
       *[other] { $computer ->
                [here] Sus carpetas estaban en el equipo perdido. Elige dónde están los archivos de cada proyecto en este equipo. Si aún no están ahí, primero recupéralos de donde los guardas.
                [unnamed] Sus carpetas estaban en el equipo perdido. Elige dónde están los archivos de cada proyecto en el equipo donde se restauró la copia. Si aún no están ahí, primero recupéralos de donde los guardas.
               *[other] Sus carpetas estaban en el equipo perdido. Elige dónde están los archivos de cada proyecto en { $computer }. Si aún no están ahí, primero recupéralos de donde los guardas.
            }
    }
recovery_open = Aún no puedes elegir un nuevo equipo principal: tus equipos siguen reuniendo los permisos que se aplican a todos ellos. Equipos que aún no han terminado: { $computers }.
    .help = Espera a que esto termine y después elige el nuevo equipo principal.
move_part_not_on_target = El Fonso necesita «{ $part }», que no está disponible en { $computer }.
    .help = En { $computer }, comprueba en Alfonso que esa parte de CortexKit esté instalada y en marcha. Después vuelve a intentar trasladar el Fonso.
name_taken_in_workspace = { $project ->
        [missing] En el espacio de trabajo «{ $workspace }» ya hay un Fonso llamado { $name }.
       *[other] En el espacio de trabajo «{ $workspace }» ya hay un Fonso llamado { $name }, en el proyecto «{ $project }».
    }
    .help = En el proyecto que quieres mover hay un Fonso con el mismo nombre. Cambia el nombre de uno de los dos y vuelve a mover el proyecto.
reports_across_workspaces = { $workspace ->
        [missing] { $fonso } depende de { $supervisor }, que no se mueve con el proyecto.
       *[other] { $fonso } depende de { $supervisor }, que se queda en el espacio de trabajo «{ $workspace }».
    }
    .help = Los dos tienen que estar en el mismo espacio de trabajo. Haz que { $fonso } dependa de otro Fonso y vuelve a mover el proyecto.
more_reports_across_workspaces = { $count ->
        [0] Hay más Fonsos que dependen de alguien que no se mueve con el proyecto.
        [one] Un Fonso más depende de alguien que no se mueve con el proyecto.
        [many] { $count } de Fonsos más dependen de alguien que no se mueve con el proyecto.
       *[other] { $count } Fonsos más dependen de alguien que no se mueve con el proyecto.
    }
ask_create_project = ¿Crear el proyecto «{ $name }» en «{ $computer }»?
ask_create_project_in = ¿Crear el proyecto «{ $name }» en el espacio de trabajo «{ $workspace }» de «{ $computer }»?
ask_create_project_and_workspace = ¿Crear en «{ $computer }» el espacio de trabajo «{ $workspace }» y, dentro de él, el proyecto «{ $name }»?
ask_create_workspace = ¿Crear el espacio de trabajo «{ $name }» en «{ $computer }»?
ask_move_project_to_workspace = ¿Mover en «{ $computer }» el proyecto «{ $name }» al espacio de trabajo «{ $workspace }»?
ask_mail_assign = ¿Permitir que «{ $fonso }» lea en «{ $computer }» el correo que llega a «{ $address }»?
ask_mail_assign_and_limit = ¿Permitir que «{ $fonso }» lea en «{ $computer }» el correo que llega a «{ $address }» y quitarle el acceso al resto del correo en todos los equipos?
ask_mail_move = ¿Reasignar a «{ $fonso }» el correo que llega a «{ $address }» en «{ $computer }»?
ask_mail_move_and_limit = ¿Reasignar a «{ $fonso }» el correo que llega a «{ $address }» en «{ $computer }» y quitarle el acceso al resto del correo en todos los equipos?
ask_mail_widen = ¿Permitir que «{ $fonso }» lea en «{ $computer }» correo que llega a «{ $address }» y que hasta ahora no podía leer?
ask_mail_lift_limit = ¿Permitir que «{ $fonso }» vuelva a usar todo el correo mediante Gmail y Apple Mail, en cada equipo que lo permita?
