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

always_approve_for_workspace = Permitir siempre añadir proyectos a este espacio de trabajo
approve_once = Permitir una vez
approve_outside_publishers_here = Si lo permites, este equipo también confiará en los editores externos que se nombran aquí, solo para esta instalación.
approve_project_folder_here = A partir de entonces, todos los Fonsos de este equipo podrán usar la carpeta del proyecto.
catalog_kind = { $kind ->
    [ability] Capacidades
    [flow] Automatizaciones
    [memory_profile] Perfiles de memoria
    [persona] Personas
    [plugin] Complementos
    [role] Roles
   *[skill] Habilidades
}
catalog_module_kind = { $kind ->
    [ability] Capacidades ({ $name })
    [flow] Automatizaciones ({ $name })
    [memory_profile] Perfiles de memoria ({ $name })
    [persona] Personas ({ $name })
    [plugin] Complementos ({ $name })
    [role] Roles ({ $name })
   *[skill] Habilidades ({ $name })
}
create_workspace_prompt = { $caller } quiere crear el espacio de trabajo «{ $target }».
create_workspace_title = { $caller }: crear el espacio de trabajo { $target }
deny = No permitir
github_skill_commit = Commit: { $commit }
github_skill_hash = SHA-256: { $hash }
github_skill_label = Habilidad de GitHub ({ -fonsos-and-projects })
github_skill_not_checked = Procede de GitHub. CortexKit no la revisa ni puede retirarla de circulación.
install_has_unapproved_publisher = Incluye paquetes de un editor externo que todavía no has aprobado.
install_packages_prompt = { $caller } quiere instalar { $target }.
install_packages_title = { $caller }: instalar { $target }
outside_publisher = Editor externo
project_kind = Tipo de proyecto
register_project_prompt = { $caller } quiere añadir el proyecto «{ $target }».
register_project_title = { $caller }: añadir el proyecto { $target }
trust_publisher_for_install = Instalar y confiar en este editor solo esta vez
