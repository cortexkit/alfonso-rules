bubblewrap_blocked = { $computer ->
        [here] Linux ne laisse pas le programme bubblewrap fonctionner sur cet ordinateur. Les commandes des Fonsos y sont moins bien protégées.
        [unnamed] Linux ne laisse pas le programme bubblewrap fonctionner sur cet autre ordinateur. Les commandes des Fonsos y sont moins bien protégées.
       *[other] Linux ne laisse pas le programme bubblewrap fonctionner sur { $computer }. Les commandes des Fonsos y sont moins bien protégées.
    }
    .short = Commandes moins bien protégées

bubblewrap_install_apt = Les commandes des Fonsos ont besoin de bubblewrap pour être mieux protégées.
    .help = Installez bubblewrap avec apt.

bubblewrap_install_dnf = Les commandes des Fonsos ont besoin de bubblewrap pour être mieux protégées.
    .help = Installez bubblewrap avec dnf.

bubblewrap_missing = { $computer ->
        [here] Les commandes des Fonsos sont moins bien protégées sur cet ordinateur. Le programme bubblewrap manque.
        [unnamed] Les commandes des Fonsos sont moins bien protégées sur cet autre ordinateur. Le programme bubblewrap manque.
       *[other] Les commandes des Fonsos sont moins bien protégées sur { $computer }. Le programme bubblewrap manque.
    }
    .short = Commandes moins bien protégées
    .help = Installez le paquet bubblewrap, puis laissez CortexKit vérifier de nouveau son état.

bubblewrap_needs_ubuntu_setup = { $computer ->
        [here] Les commandes des Fonsos sont moins bien protégées sur cet ordinateur. Des réglages supplémentaires sont nécessaires pour bubblewrap sous Ubuntu.
        [unnamed] Les commandes des Fonsos sont moins bien protégées sur cet autre ordinateur. Des réglages supplémentaires sont nécessaires pour bubblewrap sous Ubuntu.
       *[other] Les commandes des Fonsos sont moins bien protégées sur { $computer }. Des réglages supplémentaires sont nécessaires pour bubblewrap sous Ubuntu.
    }
    .short = Commandes moins bien protégées
    .help = Installez bubblewrap et chargez les règles qu’Ubuntu fournit pour ce programme.

bubblewrap_needs_update = { $computer ->
        [here] Les commandes des Fonsos sont moins bien protégées sur cet ordinateur. Le programme bubblewrap y est trop ancien.
        [unnamed] Les commandes des Fonsos sont moins bien protégées sur cet autre ordinateur. Le programme bubblewrap y est trop ancien.
       *[other] Les commandes des Fonsos sont moins bien protégées sur { $computer }. Le programme bubblewrap y est trop ancien.
    }
    .short = Commandes moins bien protégées
    .help = { $computer ->
        [here] Une version majeure plus récente du système Linux de cet ordinateur devrait inclure un bubblewrap plus récent. D’ici là, vous pouvez continuer à utiliser CortexKit tel quel.
        [unnamed] Une version majeure plus récente du système Linux de cet autre ordinateur devrait inclure un bubblewrap plus récent. D’ici là, vous pouvez continuer à utiliser CortexKit tel quel.
       *[other] Une version majeure plus récente du système Linux de { $computer } devrait inclure un bubblewrap plus récent. D’ici là, vous pouvez continuer à utiliser CortexKit tel quel.
    }

call_graph_late = « { -agent-foundational-toolkit } » n’ont pas pu terminer depuis plus d’une heure la liste des fonctions qui s’appellent les unes les autres. Les fichiers et les commandes fonctionnent. Les recherches sur ces appels peuvent être incomplètes.
    .short = Recherche d’appels entre fonctions possiblement incomplète

card_check_moved = Le réglage qui permet de confirmer que c’est vous avant une approbation se trouve maintenant dans « { -approvals } ». « { -agent-foundational-toolkit } » ne lisent plus approvals.card_check.
    .short = Vérification d’identité déplacée dans « { -approvals } »

chat_busy = L’historique des actions à annuler dans cette discussion est en cours d’utilisation.
    .help = Réessayez dans une minute.

command_lookup_unconfirmed = « { -agent-foundational-toolkit } » ne savent pas si cette commande tourne encore. Ils n’ont donc pas envoyé de demande d’arrêt.
    .short = État de la commande non confirmé
    .help = Regardez l’état de la commande.

command_message_check = « { -agent-foundational-toolkit } » vérifient si un message au sujet d’une commande en cours leur a échappé. Vous n’avez rien à faire.
    .short = Vérification d’un message au sujet d’une commande

command_message_missed = « { -agent-foundational-toolkit } » ont peut-être manqué un message au sujet d’une commande. La commande elle-même n’est pas affectée. Consultez directement sa sortie.
    .short = Un message au sujet d’une commande a pu être manqué

command_record_gone = { $computer ->
        [here] Cette commande ne figure pas dans la liste ici.
        [unnamed] Cette commande ne figure pas dans la liste sur cet autre ordinateur.
       *[other] Cette commande ne figure pas dans la liste sur { $computer }.
    }
    .help = Actualisez la liste des commandes.

command_results_delayed = « { -agent-foundational-toolkit } » ne peuvent pas transmettre certains résultats de commandes en arrière-plan pour le moment. Les fichiers et les commandes fonctionnent. Ils continuent d’essayer de les transmettre sans intervention de votre part.
    .short = Certains résultats de commandes sont retardés

command_stop_unconfirmed = « { -agent-foundational-toolkit } » n’ont pas pu confirmer l’arrêt de la commande.
    .help = Vérifiez l’état de la commande avant de réessayer.

data_folder_unusable = « { -agent-foundational-toolkit } » ne peuvent pas démarrer, car ils ne peuvent pas utiliser leur dossier de données.
    .help = Vérifiez que le disque est disponible et que l’écriture y est autorisée.

data_format_file_unreadable = { $path ->
        [missing] « { -agent-foundational-toolkit } » ne peuvent pas lire le fichier qui indique le format des données, ce qui empêche leur démarrage.
       *[other] « { -agent-foundational-toolkit } » ne peuvent pas lire le fichier { $path } qui indique le format des données, ce qui empêche leur démarrage.
    }
    .short = Démarrage bloqué : fichier de format des données illisible
    .help = Envoyez-nous un rapport pour que nous puissions examiner le problème.

data_format_needs_update = Les données enregistrées nécessitent une version plus récente des « { -agent-foundational-toolkit } ».
    .help = Mettez à jour les « { -agent-foundational-toolkit } ».

database_damaged = « { -agent-foundational-toolkit } » ne peuvent pas modifier de fichiers ni exécuter de commandes, car leur base de données est endommagée.
    .short = Impossible de modifier des fichiers ou d’exécuter des commandes
    .help = Laissez CortexKit vérifier son état. Il vous dira quoi faire.

database_part_damaged = Une partie de la base de données des « { -agent-foundational-toolkit } » est endommagée. Certaines modifications ou commandes risquent donc d’être refusées.
    .short = Certaines modifications ou commandes risquent d’être refusées
    .help = Laissez CortexKit vérifier son état. Il vous dira quoi faire.

disk_almost_full = Il ne reste que { $free } d’espace libre sur le disque qui contient les données des « { -agent-foundational-toolkit } ».
    .help = Libérez un peu d’espace.

disk_check_unavailable = « { -agent-foundational-toolkit } » n’ont pas pu vérifier combien d’espace libre reste sur leur disque.

first_check_pending = « { -agent-foundational-toolkit } » fonctionnent, mais leur première vérification n’est pas terminée.
    .help = Revenez dans quelques minutes.

first_settings_wait_for_approval = « { -agent-foundational-toolkit } » vous attendent : vérifiez et approuvez leurs réglages dans CortexKit pour que les outils démarrent.
    .short = Approuvez les réglages pour démarrer les outils

github_bot_unconfirmed = Les Fonsos ne peuvent pas écrire sur GitHub au nom de votre bot pour le moment, car « { -service-connections } » ne peuvent pas confirmer ce bot. Les autres fonctions des « { -agent-foundational-toolkit } » ne sont pas affectées.
    .short = Les Fonsos ne peuvent pas écrire au nom de votre bot GitHub

head_landlock_unavailable = Vos Fonsos ne peuvent pas exécuter eux-mêmes de commandes au niveau de sécurité choisi pour le bac à sable. Le bac à sable nécessite Linux 5.13 ou une version plus récente avec Landlock activé.
    .short = Les Fonsos ne peuvent pas exécuter de commandes à ce niveau

head_sandbox_needs_landlock = Les commandes de vos Fonsos s’exécutent sans bac à sable, car Landlock n’est pas disponible. Le bac à sable nécessite Linux 5.13 ou une version plus récente avec Landlock activé.
    .short = Commandes des Fonsos sans bac à sable

index_from_newer_version = Un index de recherche a été créé par une version plus récente des « { -agent-foundational-toolkit } ».
    .help = Mettez à jour les « { -agent-foundational-toolkit } ».

index_update_failed = { $projects ->
        [0] « { -agent-foundational-toolkit } » n’ont pas pu mettre à jour les index de recherche de certains projets. Les fichiers et les commandes fonctionnent. Les recherches dans ces projets peuvent être plus lentes ou manquer les dernières modifications.
        [1] « { -agent-foundational-toolkit } » n’ont pas pu mettre à jour l’index de recherche d’un projet. Les fichiers et les commandes fonctionnent. Les recherches dans ce projet peuvent être plus lentes ou manquer les dernières modifications.
        [many] « { -agent-foundational-toolkit } » n’ont pas pu mettre à jour les index de recherche de { $projects } de projets. Les fichiers et les commandes fonctionnent. Les recherches dans ces projets peuvent être plus lentes ou manquer les dernières modifications.
       *[other] « { -agent-foundational-toolkit } » n’ont pas pu mettre à jour les index de recherche de { $projects } projets. Les fichiers et les commandes fonctionnent. Les recherches dans ces projets peuvent être plus lentes ou manquer les dernières modifications.
    }
    .short = Des recherches peuvent manquer des modifications

indexes_preparing = « { -agent-foundational-toolkit } » préparent les index de recherche de vos projets. Vous pouvez continuer à utiliser leurs outils entre-temps.

landlock_unavailable = { $computer ->
        [here] Les agents auxiliaires ne peuvent pas exécuter de commandes sur cet ordinateur. Le bac à sable des « { -agent-foundational-toolkit } » nécessite Linux 5.13 ou une version plus récente avec Landlock activé.
        [unnamed] Les agents auxiliaires ne peuvent pas exécuter de commandes sur cet autre ordinateur. Le bac à sable des « { -agent-foundational-toolkit } » nécessite Linux 5.13 ou une version plus récente avec Landlock activé.
       *[other] Les agents auxiliaires ne peuvent pas exécuter de commandes sur { $computer }. Le bac à sable des « { -agent-foundational-toolkit } » nécessite Linux 5.13 ou une version plus récente avec Landlock activé.
    }
    .short = Les agents auxiliaires ne peuvent pas exécuter de commandes

meaning_engine_missing = La recherche par le sens est désactivée, car « { $module } » n’est pas installé. La recherche de texte fonctionne toujours.
    .help = Installez « { $module } ».

meaning_graphics_unsupported = { $computer ->
        [here] La recherche par le sens est désactivée, car le matériel graphique de cet ordinateur ne peut pas la faire fonctionner. La recherche de texte fonctionne toujours.
        [unnamed] La recherche par le sens est désactivée, car le matériel graphique de cet autre ordinateur ne peut pas la faire fonctionner. La recherche de texte fonctionne toujours.
       *[other] La recherche par le sens est désactivée, car le matériel graphique de { $computer } ne peut pas la faire fonctionner. La recherche de texte fonctionne toujours.
    }
    .short = Seule la recherche de texte est disponible

meaning_index_late = « { -agent-foundational-toolkit } » n’ont pas réussi à préparer la recherche par le sens depuis plus d’une heure. Les fichiers et les commandes fonctionnent. Les recherches peuvent être plus lentes ou trouver moins de résultats.
    .short = La recherche par le sens n’est pas prête

meaning_model_missing = La recherche par le sens est désactivée, car le modèle { $model } n’est pas installé. La recherche de texte fonctionne toujours.
    .help = Téléchargez le modèle ({ $download }).

page_file_closed = { $file ->
        [missing] « { -agent-foundational-toolkit } » ne peuvent pas ouvrir le fichier de la page, car vos règles d’accès ne le permettent pas.
       *[other] « { -agent-foundational-toolkit } » ne peuvent pas ouvrir { $file }, car vos règles d’accès ne le permettent pas.
    }
    .short = Les règles d’accès bloquent le fichier de la page

page_file_missing = { $file ->
        [missing] Le fichier de la page est introuvable.
       *[other] Le fichier de la page { $file } est introuvable.
    }
    .help = Vérifiez que le fichier sélectionné existe.

page_file_unconfirmed = { $file ->
        [missing] « { -agent-foundational-toolkit } » n’ont pas pu déterminer pourquoi le fichier de la page était illisible.
       *[other] « { -agent-foundational-toolkit } » n’ont pas pu déterminer pourquoi ils ne pouvaient pas lire { $file }.
    }
    .short = Impossible de déterminer pourquoi le fichier est illisible
    .help = Vérifiez que le fichier est disponible.

page_too_big = La page dépasse { $limit } et ne peut pas être affichée.

permission_gone = Cette autorisation enregistrée ne figure plus dans la liste.
    .help = Actualisez la liste des autorisations.

plugin_needs_update = L’extension { $plugin } est plus ancienne que la version installée des « { -agent-foundational-toolkit } ». Elle ne peut plus modifier de fichiers ni exécuter de commandes.
    .short = Mettez à jour { $plugin } pour modifier des fichiers ou exécuter des commandes
    .help = Mettez à jour l’extension.

sandbox_sockets_open = Une commande peut accéder à vos clés et mots de passe enregistrés, ainsi qu’aux fichiers propres à CortexKit, car elle peut lancer des programmes en dehors de ses limites.
    .short = Les commandes ont accès aux clés et mots de passe enregistrés

sandbox_sockets_restricted = Les commandes peuvent toujours modifier la plupart de vos fichiers et lire les fichiers propres à CortexKit. Elles ne peuvent pas utiliser Docker, votre agent SSH ni les autres programmes en dehors du projet.
    .short = Les commandes ont toujours accès à de nombreux fichiers

saved_folder_moved = « { -agent-foundational-toolkit } » ne mettent plus à jour l’index de recherche d’un dossier enregistré, car ce dossier pointe maintenant vers un autre emplacement. Ils peuvent toujours préparer les index d’autres dossiers.
    .short = L’index d’un dossier déplacé n’est plus mis à jour

saved_keys_memory_unsupported = { $computer ->
        [here] Les Fonsos ne peuvent pas utiliser les clés enregistrées sur cet ordinateur, car ce système Linux ne peut pas empêcher les programmes de lire la mémoire les uns des autres.
        [unnamed] Les Fonsos ne peuvent pas utiliser les clés enregistrées sur cet autre ordinateur, car son système Linux ne peut pas empêcher les programmes de lire la mémoire les uns des autres.
       *[other] Les Fonsos ne peuvent pas utiliser les clés enregistrées sur { $computer }, car son système Linux ne peut pas empêcher les programmes de lire la mémoire les uns des autres.
    }
    .short = Clés enregistrées bloquées : protection de la mémoire indisponible

saved_keys_need_memory_protection = { $computer ->
        [here] Les Fonsos ne peuvent pas utiliser les clés enregistrées sur cet ordinateur, car Linux y laisse les programmes lire la mémoire les uns des autres.
        [unnamed] Les Fonsos ne peuvent pas utiliser les clés enregistrées sur cet autre ordinateur, car Linux y laisse les programmes lire la mémoire les uns des autres.
       *[other] Les Fonsos ne peuvent pas utiliser les clés enregistrées sur { $computer }, car Linux y laisse les programmes lire la mémoire les uns des autres.
    }
    .short = Clés enregistrées bloquées : protection de la mémoire désactivée
    .help = Empêchez les programmes de lire la mémoire les uns des autres avec cette commande.

search_paused_disk_full = Le disque est plein. « { -agent-foundational-toolkit } » fonctionnent, mais la recherche peut manquer les dernières modifications tant qu’il n’y a pas d’espace libre.
    .short = Disque plein : la recherche peut manquer des modifications

service_setup_unfinished = « { -agent-foundational-toolkit } » ne peuvent pas démarrer leurs outils, car la configuration avec le service CortexKit n’est pas terminée. Ils continuent d’essayer sans intervention de votre part.
    .short = Les outils attendent la fin de la configuration

service_too_old = Certaines fonctions des « { -agent-foundational-toolkit } » nécessitent une version plus récente de CortexKit. Les fichiers, la recherche et les commandes fonctionnent.
    .short = Certains outils nécessitent une mise à jour de CortexKit
    .help = Mettez à jour CortexKit.

settings_disagree = « { -agent-foundational-toolkit } » ne peuvent pas démarrer, car leurs réglages ne correspondent pas à ceux de CortexKit.
    .short = Démarrage bloqué : les réglages diffèrent
    .help = Vérifiez leurs réglages, puis mettez à jour CortexKit.

settings_file_could_not_read = { $path ->
        [missing] « { -agent-foundational-toolkit } » n’ont pas pu lire leur fichier de réglages.
       *[other] « { -agent-foundational-toolkit } » n’ont pas pu lire leur fichier de réglages { $path }.
    }
    .help = Vérifiez que le fichier est disponible et lisible.

settings_file_not_utf8 = { $path ->
        [missing] Le fichier de réglages n’est pas enregistré au format de texte UTF-8.
       *[other] Le fichier de réglages { $path } n’est pas enregistré au format de texte UTF-8.
    }
    .help = Enregistrez le fichier en UTF-8.

settings_file_too_large = { $path ->
        [missing] Le fichier de réglages est trop volumineux pour être lu.
       *[other] Le fichier de réglages { $path } est trop volumineux pour être lu.
    }
    .help = Réduisez la taille du fichier.

settings_file_unusable = « { -agent-foundational-toolkit } » ne peuvent pas utiliser leur fichier de réglages. Ils utilisent les réglages par défaut et peuvent appliquer des limites plus strictes.
    .short = Les réglages par défaut sont utilisés
    .help = Vérifiez quels réglages n’ont pas pu être lus.

settings_invalid_jsonc = { $path ->
        [missing] Le fichier de réglages des « { -agent-foundational-toolkit } » contient une erreur de saisie.
       *[other] Le fichier de réglages { $path } contient une erreur de saisie.
    }
    .help = { $line ->
        [missing] Vérifiez s’il manque une virgule, un guillemet, un crochet ou une accolade.
       *[other] Près de la ligne { $line }, vérifiez s’il manque une virgule, un guillemet, un crochet ou une accolade.
    }

settings_retired_keys = Le fichier de réglages des « { -agent-foundational-toolkit } » contient d’anciens noms de réglages.
    .help = Laissez CortexKit les renommer.

settings_skipped = « { -agent-foundational-toolkit } » ignorent certains réglages de leur fichier, car ils ne peuvent pas les utiliser. Le reste fonctionne.
    .short = Certains réglages sont ignorés
    .help = Vérifiez les réglages ignorés.

settings_wait_for_approval = De nouveaux réglages pour les « { -agent-foundational-toolkit } » attendent votre approbation. En attendant, les derniers réglages que vous avez approuvés restent en vigueur.
    .short = Nouveaux réglages en attente d’approbation

starting = « { -agent-foundational-toolkit } » démarrent. Leurs outils ne sont pas encore prêts.

stop_not_allowed_here = { $computer ->
        [here] D’ici, vous pouvez voir les commandes, mais pas les arrêter.
        [unnamed] De cette façon, vous pouvez voir les commandes sur cet autre ordinateur, mais pas les arrêter.
       *[other] De cette façon, vous pouvez voir les commandes sur { $computer }, mais pas les arrêter.
    }

text_index_late = « { -agent-foundational-toolkit } » n’ont pas pu terminer l’index de recherche de texte depuis plus d’une heure. Les fichiers et les commandes fonctionnent. Les recherches peuvent être plus lentes ou trouver moins de résultats.
    .short = La recherche de texte peut être incomplète

too_busy_to_check = « { -agent-foundational-toolkit } » fonctionnent, mais ils ont trop à faire pour vérifier leur état en ce moment.
    .help = Revenez dans quelques minutes.

tools_not_ready = « { -agent-foundational-toolkit } » n’ont pas pu préparer leurs outils.
    .help = Redémarrez les « { -agent-foundational-toolkit } ». Si cela ne suffit pas, laissez CortexKit vérifier son état.

undo_history_exists = La discussion qui doit recevoir l’historique des actions à annuler a déjà le sien.

undo_history_of_another_fonso = L’historique des actions à annuler ne peut pas être copié d’un Fonso à un autre.

undo_history_unconfirmed = « { -agent-foundational-toolkit } » n’ont pas pu confirmer que l’historique des actions à annuler a été copié.
    .help = Avant de réessayer, vérifiez si vous pouvez annuler une action dans la nouvelle discussion.

windows_sandbox_launcher_invalid = « { -agent-foundational-toolkit } » n’ont pas pu vérifier le programme { $program } qui démarre le bac à sable de Windows.
    .help = Réinstallez les « { -agent-foundational-toolkit } ».

windows_sandbox_launcher_missing = Le programme { $program } qui démarre le bac à sable de Windows est introuvable.
    .help = Réinstallez les « { -agent-foundational-toolkit } ».

windows_sandbox_needs_shell = Le bac à sable de Windows nécessite PowerShell 7 ou Git Bash.
    .help = Installez PowerShell 7 avec cette commande, ou installez Git Bash.

windows_sandbox_needs_update = Le bac à sable nécessite Windows 11 avec les dernières mises à jour.
    .help = Lancez Windows Update et redémarrez l’ordinateur.

local_secret_allow_hour = Autoriser pendant une heure

local_secret_allow_hours = { $hours ->
        [1] Autoriser pendant une heure
        [one] Autoriser pendant { $hours } heure
        [many] Autoriser pendant { $hours } d’heures
       *[other] Autoriser pendant { $hours } heures
    }
local_secret_allow_once = Autoriser une fois
local_secret_allow_session = Autoriser jusqu’à la fin de cette discussion
local_secret_command = Commande
local_secret_decline = Refuser
local_secret_expects = Résultat attendu par le Fonso
local_secret_folder = Dossier
local_secret_git_fetch_prompt = Autoriser Git à télécharger des données depuis { $repository } avec vos identifiants enregistrés ?
local_secret_git_fetch_title = Autoriser le téléchargement avec Git ?
local_secret_git_how = Fonctionnement
local_secret_git_push_prompt = Autoriser Git à envoyer des modifications vers { $repository } avec vos identifiants enregistrés ?
local_secret_git_push_title = Autoriser l’envoi de modifications avec Git ?
local_secret_git_token = Git ne voit jamais vos identifiants. « { -agent-foundational-toolkit } » les ajoute uniquement aux requêtes envoyées à { $host }.
local_secret_purpose = Selon le Fonso
local_secret_send = Envoyer
local_secret_ssh_allows = Ce que vous autorisez en acceptant
local_secret_ssh_passphrase = Mot de passe de la clé SSH { $file }
local_secret_ssh_passphrase_prompt = « { -agent-foundational-toolkit } » reçoit le mot de passe et s’en sert pour déverrouiller la clé SSH. Ni le Fonso ni le programme SSH ne voient jamais le mot de passe. Une fois la connexion établie, le Fonso peut exécuter n’importe quelle commande sur { $host } sous le compte { $user }.
local_secret_ssh_passphrase_title = Saisir le mot de passe de la clé SSH { $file } pour se connecter à { $user }@{ $host } ?
local_secret_ssh_prompt = Se connecter à { $user }@{ $host } avec votre clé SSH ?
local_secret_ssh_shell = Une fois la connexion établie, le Fonso peut exécuter n’importe quelle commande sur { $host } sous le compte { $user }.
local_secret_ssh_title = Autoriser la connexion par SSH ?
local_secret_sudo_password = Mot de passe du compte { $user } sur { $computer }
local_secret_sudo_prompt = S’exécute en tant qu’administrateur et hors du bac à sable, avec un accès complet à tout l’ordinateur. Le mot de passe ne sert qu’à cette commande. Le Fonso ne le voit jamais.
local_secret_sudo_title = Saisir le mot de passe pour exécuter une commande en tant qu’administrateur sur { $computer } ?
local_secret_undoable = Selon le Fonso, cette action est-elle réversible ?
local_secret_undoable_no = Non
local_secret_undoable_unknown = Le Fonso ne le sait pas
local_secret_undoable_yes = Oui
sandbox_escape_agent_writable = Votre accord est demandé à chaque fois, car un Fonso pourrait modifier un programme que cette commande peut lancer.

permission_bash = Cette commande nécessite votre autorisation.
permission_macos_steps = Dans « Réglages Système » → « Confidentialité et sécurité » → « Fichiers et dossiers », autorisez { $program } à accéder à ce dossier, puis réessayez.
permission_read_file = S’applique uniquement à la lecture de ce fichier.
permission_read_tree = S’applique à la lecture de tout ce qui est dans ce dossier et ses sous-dossiers, sauf les emplacements toujours inaccessibles, comme les identifiants enregistrés.
permission_remote_read = { $agent } sur { $computer } veut lire des fichiers dans { $folder }.
permission_remote_write = { $agent } sur { $computer } veut lire et modifier des fichiers dans { $folder }.
permission_write_file = S’applique uniquement à la lecture et à la modification de ce fichier.
permission_write_tree = S’applique à la lecture et à la modification de tout ce qui est dans ce dossier et ses sous-dossiers, sauf les emplacements toujours inaccessibles, comme les identifiants enregistrés.

permission_row_programs = Exécution autorisée hors du bac à sable : { $programs }
permission_row_programs_with_checkouts = Exécution autorisée hors du bac à sable : { $programs }. Aussi dans ces copies de travail : { $checkouts }
permission_row_read_file = lire le fichier { $file }
permission_row_read_tree = lire les fichiers dans { $folder }
permission_row_remote_read = { $agent } sur { $computer }, lecture seule
permission_row_remote_write = { $agent } sur { $computer }, lecture et modification
permission_row_write_file = lire et modifier le fichier { $file }
permission_row_write_tree = lire et modifier les fichiers dans { $folder }

only_this_program_runs_outside = Seul ce programme s’exécute hors du bac à sable. Le reste de la commande reste dans le bac à sable.
program_door_can_change_whole_login = « { $program } » peut modifier tout ce que votre compte utilisateur peut modifier.
program_door_can_open_any_folder = « { $program } » peut donner à une commande accès à n’importe quel dossier de cet ordinateur.
program_door_pin_changed = « { $program } » a changé depuis que vous l’avez autorisé.
program_door_runs_project_code = « { $program } » exécute des fichiers de ce projet. Avec « Toujours autoriser », un Fonso peut exécuter n’importe quoi hors du bac à sable par l’intermédiaire de ce programme.
program_door_runs_project_files = « { $program } » exécute des fichiers de ce projet.
sudo_consent_dont_run = Ne pas exécuter
sudo_consent_fingerprint = La commande obtient un accès complet à tout l’ordinateur. Après votre accord, votre Mac vous demandera, sur son propre écran, votre empreinte ou votre mot de passe.
sudo_consent_full_access = La commande obtient un accès complet à tout l’ordinateur.
sudo_consent_run_once = Exécuter une fois
sudo_consent_title = Exécuter une commande en tant qu’administrateur sur { $computer } ?
