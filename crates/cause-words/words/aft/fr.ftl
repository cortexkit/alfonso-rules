local_secret_allow_hours = { $hours ->
        [1] Autoriser pendant une heure
        [one] Autoriser pendant { $hours } heure
        [many] Autoriser pendant { $hours } d’heures
       *[other] Autoriser pendant { $hours } heures
    }
local_secret_allow_once = Autoriser une fois
local_secret_allow_session = Autoriser pour cette discussion
local_secret_command = Commande
local_secret_decline = Refuser
local_secret_expects = Résultat attendu par le Fonso
local_secret_folder = Dossier
local_secret_git_fetch_prompt = Autoriser Git à télécharger des données depuis { $repository } avec votre session enregistrée ?
local_secret_git_fetch_title = Autoriser le téléchargement avec Git ?
local_secret_git_how = Fonctionnement
local_secret_git_push_prompt = Autoriser Git à envoyer des modifications vers { $repository } avec votre session enregistrée ?
local_secret_git_push_title = Autoriser l’envoi de modifications avec Git ?
local_secret_git_token = Git ne voit jamais le token de votre session. « { -agent-foundational-toolkit } » ajoute votre session enregistrée uniquement aux requêtes envoyées à { $host }.
local_secret_purpose = Selon le Fonso
local_secret_send = Envoyer
local_secret_ssh_allows = Ce que cela permet
local_secret_ssh_passphrase = Mot de passe de la clé SSH { $file }
local_secret_ssh_passphrase_prompt = « { -agent-foundational-toolkit } » reçoit le mot de passe et s’en sert pour déverrouiller la clé SSH. Le programme SSH ne voit jamais le mot de passe. Une fois la connexion établie, le Fonso peut exécuter n’importe quelle commande sur { $host } sous le compte { $user }.
local_secret_ssh_passphrase_title = Saisir le mot de passe de la clé SSH { $file } pour se connecter à { $user }@{ $host } ?
local_secret_ssh_prompt = Se connecter à { $user }@{ $host } avec votre clé SSH ?
local_secret_ssh_shell = Une fois la connexion établie, le Fonso peut exécuter n’importe quelle commande sur { $host } sous le compte { $user }.
local_secret_ssh_title = Autoriser la connexion par SSH ?
local_secret_sudo_password = Mot de passe du compte { $user } sur { $computer }
local_secret_sudo_prompt = S’exécute en tant qu’administrateur et hors du bac à sable, avec un accès complet à tout l’ordinateur.
local_secret_sudo_title = Saisir le mot de passe pour exécuter une commande en tant qu’administrateur sur { $computer } ?
local_secret_undoable = Selon le Fonso, cette action peut-elle être annulée ?
local_secret_undoable_no = Non
local_secret_undoable_unknown = Le Fonso ne le sait pas
local_secret_undoable_yes = Oui
permission_bash = Cette commande nécessite votre autorisation.
permission_macos_steps = Dans « Réglages Système » → « Confidentialité et sécurité » → « Fichiers et dossiers », autorisez { $program } à accéder à ce dossier, puis réessayez.
permission_read_file = S’applique uniquement à la lecture de ce fichier.
permission_read_tree = S’applique à la lecture de tout ce qui est dans ce dossier, sauf les emplacements toujours fermés, comme les identifiants enregistrés.
permission_remote_read = { $agent } sur { $computer } veut lire des fichiers dans { $folder }.
permission_remote_write = { $agent } sur { $computer } veut lire et modifier des fichiers dans { $folder }.
permission_write_file = S’applique uniquement à la lecture et à la modification de ce fichier.
permission_write_tree = S’applique à la lecture et à la modification de tout ce qui est dans ce dossier, sauf les emplacements toujours fermés, comme les identifiants enregistrés.

permission_row_programs = Peut s’exécuter hors du bac à sable : { $programs }
permission_row_programs_with_checkouts = Peut s’exécuter hors du bac à sable : { $programs }. Aussi dans ces copies de travail : { $checkouts }
permission_row_read_file = lire le fichier { $file }
permission_row_read_tree = lire les fichiers dans { $folder }
permission_row_remote_read = { $agent } sur { $computer }
permission_row_remote_write = { $agent } sur { $computer }
permission_row_write_file = lire et modifier le fichier { $file }
permission_row_write_tree = lire et modifier les fichiers dans { $folder }
