setting_unusable = { $effect ->
        [not_started] { $setting ->
                [missing] Un réglage de « { -third-party-harnesses } » ne peut pas être utilisé, donc aucune discussion ne démarre dans les programmes d’agents.
               *[other] Le réglage { $setting } ne peut pas être utilisé, donc aucune discussion ne démarre dans les programmes d’agents.
            }
        [part_left_out] { $setting ->
                [missing] Un réglage de « { -third-party-harnesses } » ne peut pas être utilisé, donc cette partie est ignorée.
               *[other] Le réglage { $setting } ne peut pas être utilisé, donc cette partie est ignorée.
            }
        [defaults] { $setting ->
                [missing] Un réglage de « { -third-party-harnesses } » ne peut pas être utilisé, donc la valeur par défaut s’applique.
               *[other] Le réglage { $setting } ne peut pas être utilisé, donc la valeur par défaut s’applique.
            }
       *[other] { $setting ->
                [missing] Un réglage de « { -third-party-harnesses } » ne peut pas être utilisé.
               *[other] Le réglage { $setting } ne peut pas être utilisé.
            }
    }
    .help = Corrigez-le dans les réglages.
settings_not_approved = Les réglages de « { -third-party-harnesses } » attendent votre approbation. D’ici là, les valeurs par défaut s’appliquent.
    .help = Regardez-les et approuvez-les.
vault_not_answering = « { -third-party-harnesses } » attend « { -credential-vault } », donc aucune discussion ne démarre encore dans les programmes d’agents.
    .help = Si le coffre est verrouillé, déverrouillez-le.
data_from_much_older = Ces discussions viennent d’une version trop ancienne pour la version en cours d’utilisation.
    .help = Installez d’abord une version intermédiaire, puis celle-ci. Vos discussions sont conservées.
older_programs_running = Des programmes d’agents lancés par une version précédente travaillent encore. Quand ils auront fini, les nouvelles discussions démarreront automatiquement.
folder_closed = Le dossier contenant vos discussions ne peut pas être ouvert avec votre compte utilisateur : { $folder }.
    .help = Donnez à votre compte utilisateur le droit d’y lire et d’y écrire.
restore_unfinished = La restauration des discussions depuis la sauvegarde s’est arrêtée en cours de route. Aucune discussion n’est perdue.
    .help = Relancez la même restauration.
data_not_open = Les discussions ne sont pas encore ouvertes. Après une mise à jour, cela peut prendre un moment.
start_unclear = « { -third-party-harnesses } » ne démarre pas, et la raison est introuvable.
    .help = Laissez { -cortexkit } se vérifier lui-même.
start_failed = « { -third-party-harnesses } » n’a pas pu démarrer. Un nouvel essai se fera automatiquement.
    .help = Si cela continue, laissez { -cortexkit } se vérifier lui-même.
service_not_connected = « { -third-party-harnesses } » a perdu sa connexion à { -cortexkit }. Elle se rétablira automatiquement.
service_too_old = { -cortexkit } est trop ancien pour cette version de « { -third-party-harnesses } ».
    .help = Installez les mises à jour.
bus_not_reachable = « { -message-bus } » n’est pas joignable. Les discussions se poursuivent, mais les informations à leur sujet arriveront peut-être en retard.
program_not_ready = { $program ->
        [missing] L’un des programmes d’agents ne fonctionne pas encore. Un nouvel essai se fera automatiquement.
       *[other] { $program } ne fonctionne pas encore. Un nouvel essai se fera automatiquement.
    }
program_silent = { $program ->
        [missing] { $chats ->
                [0] Un programme d’agents ne donne plus signe de vie depuis longtemps dans certaines discussions.
                [1] Un programme d’agents ne donne plus signe de vie depuis longtemps dans une discussion.
                [many] Un programme d’agents ne donne plus signe de vie depuis longtemps dans { $chats } de discussions.
               *[other] Un programme d’agents ne donne plus signe de vie depuis longtemps dans { $chats } discussions.
            }
       *[other] { $chats ->
                [0] { $program } ne donne plus signe de vie depuis longtemps dans certaines discussions.
                [1] { $program } ne donne plus signe de vie depuis longtemps dans une discussion.
                [many] { $program } ne donne plus signe de vie depuis longtemps dans { $chats } de discussions.
               *[other] { $program } ne donne plus signe de vie depuis longtemps dans { $chats } discussions.
            }
    }
    .help = Attendez ou arrêtez ce qui n’avance pas.
effort_unavailable = { $program } n’a pas pu utiliser { $effort } avec { $model } chez { $provider }.
    .help = Choisissez un autre niveau de réflexion.
events_not_kept = Certaines nouvelles des discussions n’ont pas pu être enregistrées, donc une liste montre peut-être quelque chose d’ancien.
    .help = Ouvrez la discussion pour voir où elle en est vraiment.
cleanup_waits = { $program ->
        [missing] Les copies de discussions supprimées ne sont pas encore retirées d’un programme d’agents. Un nouvel essai se fera automatiquement.
       *[other] Les copies de discussions supprimées ne sont pas encore retirées de { $program }. Un nouvel essai se fera automatiquement.
    }
usage_records_closed = Le coût des réponses des programmes d’agents ne peut pas être enregistré en ce moment, donc « { -spending-tracker } » affiche peut-être trop peu.
    .help = Vérifiez que le disque n’est pas plein.
usage_reports_wait = Des rapports sur vos comptes attendent « { -ai-model-routing } ». Ils seront envoyés automatiquement plus tard.
restored_chats_unread = { $chats ->
        [missing] Certaines discussions de la sauvegarde ne peuvent pas être lues, donc vous ne pouvez pas y écrire.
        [0] Certaines discussions de la sauvegarde ne peuvent pas être lues, donc vous ne pouvez pas y écrire.
        [1] Une discussion de la sauvegarde ne peut pas être lue, donc vous ne pouvez pas y écrire.
        [many] { $chats } de discussions de la sauvegarde ne peuvent pas être lues, donc vous ne pouvez pas y écrire.
       *[other] { $chats } discussions de la sauvegarde ne peuvent pas être lues, donc vous ne pouvez pas y écrire.
    }
    .help = Restaurez-les encore une fois depuis la sauvegarde.
moved_chats_differ = { $chats ->
        [missing] Certaines discussions reçues ne correspondent pas à celles qui ont été envoyées et restent donc fermées.
        [0] Certaines discussions reçues ne correspondent pas à celles qui ont été envoyées et restent donc fermées.
        [1] Une discussion reçue ne correspond pas à celle qui a été envoyée et reste donc fermée.
        [many] { $chats } de discussions reçues ne correspondent pas à celles qui ont été envoyées et restent donc fermées.
       *[other] { $chats } discussions reçues ne correspondent pas à celles qui ont été envoyées et restent donc fermées.
    }
    .help = Les discussions sont toujours intactes là d’où elles viennent. Refaites le déplacement.
backup_waits = { $since ->
        [missing] { $chats ->
                [missing] Certaines discussions n’ont pas été sauvegardées depuis plus d’une heure. Un nouvel essai se fera automatiquement.
                [0] Certaines discussions n’ont pas été sauvegardées depuis plus d’une heure. Un nouvel essai se fera automatiquement.
                [1] Une discussion n’a pas été sauvegardée depuis plus d’une heure. Un nouvel essai se fera automatiquement.
                [many] { $chats } de discussions n’ont pas été sauvegardées depuis plus d’une heure. Un nouvel essai se fera automatiquement.
               *[other] { $chats } discussions n’ont pas été sauvegardées depuis plus d’une heure. Un nouvel essai se fera automatiquement.
            }
       *[other] { $chats ->
                [missing] Certaines discussions n’ont pas été sauvegardées depuis ce moment : { $since }. Un nouvel essai se fera automatiquement.
                [0] Certaines discussions n’ont pas été sauvegardées depuis ce moment : { $since }. Un nouvel essai se fera automatiquement.
                [1] Une discussion n’a pas été sauvegardée depuis ce moment : { $since }. Un nouvel essai se fera automatiquement.
                [many] { $chats } de discussions n’ont pas été sauvegardées depuis ce moment : { $since }. Un nouvel essai se fera automatiquement.
               *[other] { $chats } discussions n’ont pas été sauvegardées depuis ce moment : { $since }. Un nouvel essai se fera automatiquement.
            }
    }
login_part_failed = { $company ->
        [missing] { $program } n’a pas pu se connecter à un compte.
       *[other] { $program } n’a pas pu se connecter au compte chez { $company }.
    }
    .help = Vérifiez votre session, puis réessayez.
extension_not_loaded = { $program ->
        [missing] Une partie de { -cortexkit } n’a pas pu être chargée dans un programme d’agents.
       *[other] Une partie de { -cortexkit } n’a pas pu être chargée dans { $program }.
    }
    .help = Installez les mises à jour. Si cela continue, laissez { -cortexkit } se vérifier lui-même.
steps_refused = { $chats ->
        [missing] Certaines discussions n’ont pas pu avancer plusieurs fois de suite.
        [0] Certaines discussions n’ont pas pu avancer plusieurs fois de suite.
        [1] Une discussion n’a pas pu avancer plusieurs fois de suite.
        [many] { $chats } de discussions n’ont pas pu avancer plusieurs fois de suite.
       *[other] { $chats } discussions n’ont pas pu avancer plusieurs fois de suite.
    }
    .help = Ouvrez les discussions concernées. Chacune indique la raison.

program_missing = Le programme { $program } n’est pas installé.
    .help = Installez-le pour l’utiliser dans vos discussions.
program_missing_for_plan = { $provider ->
        [missing] Votre abonnement ne fonctionne qu’avec le programme { $program }, qui n’est pas installé.
       *[other] Votre abonnement { $provider } ne fonctionne qu’avec le programme { $program }, qui n’est pas installé.
    }
    .help = Installez { $program }.
program_missing_for_chats = Vous avez des discussions dans le programme { $program }, mais il n’est pas installé, donc elles ne peuvent pas continuer.
    .help = Installez { $program }.
pi_from_npm_needed = C’est à vous d’installer Pi. { -cortexkit } ne peut pas le faire.
    .help = Installez-le, puis réessayez.
program_too_old = { $needed ->
        [missing] La version de { $program } est trop ancienne pour { -cortexkit }.
       *[other] La version de { $program } est trop ancienne pour { -cortexkit }. Il faut la version { $needed } ou une plus récente.
    }
    .help = Mettez { $program } à jour.
program_has_fault = { $program } { $version } a un défaut connu, donc cette version n’est pas utilisée.
    .help = Installez une autre version de { $program }.
program_does_not_start = Le programme { $program } est installé, mais ne démarre pas.
    .help = Réinstallez-le.
program_incomplete = Des fichiers de { $program } manquent ou ont été modifiés.
    .help = Réinstallez-le.
program_switched_off = { $program } est désactivé.
    .help = Activez-le pour l’utiliser dans vos discussions.
program_not_for_system = { $program } n’existe pas pour ce type d’ordinateur.
program_not_offered = { -cortexkit } n’a pas de version testée de { $program } à installer.
    .help = Réessayez plus tard ou installez { $program } vous-même.
company_forbids = Les règles de votre entreprise n’autorisent pas ce dont { -cortexkit } a besoin pour utiliser { $program }.
    .help = Demandez à la personne qui gère l’ordinateur.
machine_settings_in_way = { $program } n’est pas lancé, car des réglages valables pour tout l’ordinateur changeraient son fonctionnement : { $file }.
    .help = Déplacez ce fichier ailleurs ou demandez à la personne qui gère l’ordinateur.
download_failed = { $program } n’a pas pu être téléchargé.
    .help = { $computer ->
        [here] Vérifiez la connexion à internet de cet ordinateur, puis réessayez.
        [unnamed] Vérifiez la connexion à internet de l’ordinateur, puis réessayez.
       *[other] Vérifiez la connexion à internet de { $computer }, puis réessayez.
    }
download_damaged = Ce qui a été téléchargé pour { $program } n’est pas le fichier testé, donc il n’a pas été utilisé.
    .help = Réessayez. Sur le réseau d’une entreprise, quelque chose modifie peut-être les fichiers en chemin.
install_took_too_long = L’installation de { $program } a pris trop de temps et a été arrêtée.
    .help = Fermez d’autres programmes, puis réessayez.
install_already_running = { $program } est déjà en cours d’installation ou de retrait.
    .help = Attendez que ce soit terminé.
install_folder_unsafe = D’autres personnes peuvent écrire dans le dossier des programmes installés, donc { -cortexkit } ne l’utilise pas : { $folder }.
    .help = Retirez à tous sauf à vous le droit d’y écrire.
install_records_damaged = Les données sur les programmes d’agents installés sont endommagées.
    .help = Réinstallez les programmes. Vos discussions sont conservées.
program_in_use = { $program } ne peut pas encore être retiré, car des discussions l’utilisent.
    .help = Attendez qu’elles soient terminées ou arrêtez-les.
version_list_old = La liste des programmes d’agents testés a expiré, et aucune liste plus récente n’a pu être obtenue. Date d’expiration : { DAY($since) }.
    .help = Vérifiez la connexion à internet, puis réessayez.
version_list_missing = La liste des programmes d’agents testés n’a pas encore pu être obtenue.
    .help = Vérifiez la connexion à internet, puis réessayez.
version_list_damaged = La liste des programmes d’agents testés n’est pas fiable, donc rien n’est installé à partir d’elle.
    .help = Réessayez plus tard.
clock_wrong = { $computer ->
        [here] L’horloge de cet ordinateur semble mal réglée. Elle indique ceci : { $shown }.
        [unnamed] L’horloge d’un ordinateur semble mal réglée. Elle indique ceci : { $shown }.
       *[other] L’horloge de { $computer } semble mal réglée. Elle indique ceci : { $shown }.
    }
    .help = Réglez la date et l’heure.
newer_cortexkit_needed = { $program ->
        [missing] Pour cela, il faut une version plus récente de { -cortexkit }.
       *[other] { $program } a besoin d’une version plus récente de { -cortexkit }.
    }
    .help = Installez les mises à jour.
installation_damaged = Une partie de « { -third-party-harnesses } » manque ou a été modifiée.
    .help = Réinstallez « { -third-party-harnesses } ». Vos discussions sont conservées.
others_can_read = { $computer ->
        [here] D’autres personnes qui utilisent cet ordinateur peuvent lire vos discussions : { $folder }.
        [unnamed] D’autres personnes qui utilisent l’ordinateur peuvent lire vos discussions : { $folder }.
       *[other] D’autres personnes qui utilisent { $computer } peuvent lire vos discussions : { $folder }.
    }
    .help = Retirez à tous sauf à vous le droit de lire ce dossier.
