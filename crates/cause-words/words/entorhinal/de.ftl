agent_coordination_not_running = Auf den Start der Agentenkoordination warten
    .help = Wähle danach den neuen Projektordner noch einmal aus.

agent_coordination_too_old = Zuerst die Agentenkoordination aktualisieren
    .help = Wähle danach den neuen Projektordner noch einmal aus.

agents_and_projects_too_old = Zuerst „Fonsos und Projekte“ aktualisieren
    .help = Wähle danach den neuen Projektordner noch einmal aus.

fonsos_not_taken_over = Die Fonsos aus der Sicherung übernehmen
    .help = In der Sicherung steht nicht, von welchem Computer sie ist. Deshalb wurden die Fonsos nicht automatisch übernommen. Du kannst das unter „Computer“ tun.

connect_first = { $computer ->
        [missing] Den Computer zuerst mit einem deiner anderen Computer verbinden
       *[other] Den Computer zuerst mit { $computer } verbinden
    }
    .help = { $computer ->
        [missing] Der verlorene Computer hat seine Fonsos mit deinen anderen Computern geteilt. Verbinde den Computer, auf dem du die Sicherung wiederherstellen willst, mit einem davon. Starte die Wiederherstellung danach noch einmal.
       *[other] Der verlorene Computer hat seine Fonsos mit deinen anderen Computern geteilt. Verbinde den Computer, auf dem du die Sicherung wiederherstellen willst, mit { $computer }. Starte die Wiederherstellung danach noch einmal.
    }
other_group = Diese Sicherung lässt sich nicht auf einem Computer wiederherstellen, der schon zu einem Verbund mit anderen Computern gehört.
    .help = Stelle sie auf einem Computer wieder her, der zu keinem solchen Verbund gehört.
fonsos_waiting_for_fleet = Warten, bis dein Hauptcomputer erreichbar ist
    .help = Dann kommen die Fonsos des verlorenen Computers von selbst zurück. Falls der Hauptcomputer ausgeschaltet ist, schalte ihn ein.
projects_need_folder = { $projects ->
        [one] Einen Ordner für das Projekt { $projects } auswählen
       *[other] Ordner für diese Projekte auswählen: { $projects }
    }
    .help = { $projects ->
        [one] { $computer ->
                [here] Der Ordner war auf dem verlorenen Computer. Wähle aus, wo die Dateien des Projekts auf diesem Computer liegen. Falls sie dort noch fehlen, hol sie zuerst von da, wo du sie aufbewahrst.
                [unnamed] Der Ordner war auf dem verlorenen Computer. Wähle aus, wo die Dateien des Projekts auf dem Computer mit der wiederhergestellten Sicherung liegen. Falls sie dort noch fehlen, hol sie zuerst von da, wo du sie aufbewahrst.
               *[other] Der Ordner war auf dem verlorenen Computer. Wähle aus, wo die Dateien des Projekts auf { $computer } liegen. Falls sie dort noch fehlen, hol sie zuerst von da, wo du sie aufbewahrst.
            }
       *[other] { $computer ->
                [here] Die Ordner waren auf dem verlorenen Computer. Wähle für jedes Projekt aus, wo seine Dateien auf diesem Computer liegen. Falls sie dort noch fehlen, hol sie zuerst von da, wo du sie aufbewahrst.
                [unnamed] Die Ordner waren auf dem verlorenen Computer. Wähle für jedes Projekt aus, wo seine Dateien auf dem Computer mit der wiederhergestellten Sicherung liegen. Falls sie dort noch fehlen, hol sie zuerst von da, wo du sie aufbewahrst.
               *[other] Die Ordner waren auf dem verlorenen Computer. Wähle für jedes Projekt aus, wo seine Dateien auf { $computer } liegen. Falls sie dort noch fehlen, hol sie zuerst von da, wo du sie aufbewahrst.
            }
    }
recovery_open = Du kannst noch keinen neuen Hauptcomputer wählen. Deine Computer führen noch die Berechtigungen zusammen, die für sie alle gelten. Computer, auf denen das noch läuft: { $computers }.
    .help = Warte, bis das abgeschlossen ist, und wähle dann den neuen Hauptcomputer.
move_part_not_on_target = „{ $part }“ lässt sich auf { $computer } nicht verwenden. Der Fonso braucht diesen Teil von CortexKit.
    .help = Prüfe auf { $computer } in Alfonso, ob dieser Teil installiert ist und läuft. Versuch dann noch einmal, den Fonso zu verschieben.
name_taken_in_workspace = { $project ->
        [missing] Im Arbeitsbereich „{ $workspace }“ gibt es schon einen Fonso namens { $name }.
       *[other] Im Arbeitsbereich „{ $workspace }“ gibt es schon einen Fonso namens { $name }, und zwar im Projekt „{ $project }“.
    }
    .help = Ein Fonso in dem Projekt, das du verschieben willst, heißt genauso. Gib einem der beiden einen anderen Namen und verschiebe das Projekt dann noch einmal.
reports_across_workspaces = { $workspace ->
        [missing] { $fonso } berichtet an { $supervisor }, und { $supervisor } zieht nicht mit um.
       *[other] { $fonso } berichtet an { $supervisor }, und { $supervisor } bleibt im Arbeitsbereich „{ $workspace }“.
    }
    .help = Beide müssen im selben Arbeitsbereich sein. Ändere, an wen { $fonso } berichtet, und verschiebe das Projekt dann noch einmal.
more_reports_across_workspaces = { $count ->
        [0] Weitere Fonsos berichten an jemanden, der nicht mit umzieht.
        [one] Ein weiterer Fonso berichtet an jemanden, der nicht mit umzieht.
       *[other] { $count } weitere Fonsos berichten an jemanden, der nicht mit umzieht.
    }
ask_create_project = Projekt „{ $name }“ auf „{ $computer }“ erstellen?
ask_create_project_in = Projekt „{ $name }“ im Arbeitsbereich „{ $workspace }“ auf „{ $computer }“ erstellen?
ask_create_project_and_workspace = Den Arbeitsbereich „{ $workspace }“ auf „{ $computer }“ anlegen und darin das Projekt „{ $name }“ erstellen?
ask_create_workspace = Arbeitsbereich „{ $name }“ auf „{ $computer }“ erstellen?
ask_move_project_to_workspace = Auf „{ $computer }“ das Projekt „{ $name }“ in den Arbeitsbereich „{ $workspace }“ verschieben?
ask_mail_assign = Darf „{ $fonso }“ die E-Mails an „{ $address }“ auf „{ $computer }“ lesen?
ask_mail_assign_and_limit = „{ $fonso }“ erlauben, auf „{ $computer }“ die E-Mails an „{ $address }“ zu lesen, und ihm auf allen Computern den Zugriff auf andere E-Mails entziehen?
ask_mail_move = Auf „{ $computer }“ die E-Mails an „{ $address }“ stattdessen „{ $fonso }“ zuweisen?
ask_mail_move_and_limit = Auf „{ $computer }“ die E-Mails an „{ $address }“ stattdessen „{ $fonso }“ zuweisen und ihm auf allen Computern den Zugriff auf andere E-Mails entziehen?
ask_mail_widen = „{ $fonso }“ auf „{ $computer }“ erlauben, E-Mails an „{ $address }“ zu lesen, auf die er derzeit keinen Zugriff hat?
ask_mail_lift_limit = Darf „{ $fonso }“ wieder alle E-Mails über Gmail und Apple Mail nutzen, auf jedem Computer, der es erlaubt?

always_approve_for_workspace = Neue Projekte in diesem Arbeitsbereich immer erlauben
approve_once = Einmal erlauben
approve_outside_publishers_here = Wenn du es erlaubst, vertraut dieser Computer auch den hier genannten externen Herausgebern, aber nur für diese Installation.
approve_project_folder_here = Alle Fonsos auf diesem Computer dürfen dann den Projektordner verwenden.
catalog_kind = { $kind ->
    [ability] Fähigkeiten
    [flow] Automatisierungen
    [memory_profile] Gedächtnisprofile
    [persona] Personas
    [plugin] Plugins
    [role] Rollen
   *[skill] Skills
}
catalog_module_kind = { $kind ->
    [ability] Fähigkeiten ({ $name })
    [flow] Automatisierungen ({ $name })
    [memory_profile] Gedächtnisprofile ({ $name })
    [persona] Personas ({ $name })
    [plugin] Plugins ({ $name })
    [role] Rollen ({ $name })
   *[skill] Skills ({ $name })
}
create_workspace_prompt = { $caller } möchte den Arbeitsbereich „{ $target }“ erstellen.
create_workspace_title = { $caller }: Arbeitsbereich { $target } erstellen
deny = Nicht erlauben
github_skill_commit = Commit: { $commit }
github_skill_hash = SHA-256: { $hash }
github_skill_label = Skill von GitHub ({ -fonsos-and-projects })
github_skill_not_checked = Von GitHub. CortexKit prüft den Skill nicht und kann ihn nicht zurückziehen.
install_has_unapproved_publisher = Dazu gehören Pakete von einem externen Herausgeber, den du noch nicht genehmigt hast.
install_packages_prompt = { $caller } möchte { $target } installieren.
install_packages_title = { $caller }: { $target } installieren
outside_publisher = Externer Herausgeber
project_kind = Art des Projekts
register_project_prompt = { $caller } möchte das Projekt „{ $target }“ hinzufügen.
register_project_title = { $caller }: Projekt { $target } hinzufügen
trust_publisher_for_install = Installieren und diesem Herausgeber nur diesmal vertrauen
