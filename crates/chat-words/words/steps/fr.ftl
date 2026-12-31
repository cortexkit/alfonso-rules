work_other_title = Travail : { $action }
work_other_now = Gère les agents auxiliaires
work_run_title = Démarrer un agent auxiliaire
work_run_now = Démarre un agent auxiliaire
work_accept_title = Accepter un travail remis
work_accept_now = Accepte le travail remis par un agent auxiliaire
work_reject_title = Refuser un travail remis
work_reject_now = Refuse le travail remis par un agent auxiliaire
work_read_title = Lire un travail remis
work_read_now = Lit le travail remis par un agent auxiliaire
work_answer_title = Répondre à un agent auxiliaire
work_answer_now = Répond à un agent auxiliaire
work_wait_title = Attendre un agent auxiliaire
work_wait_now = Attend un agent auxiliaire
work_stop_title = Arrêter un agent auxiliaire
work_stop_now = Arrête un agent auxiliaire
work_list_title = Lister le travail confié
work_list_now = Liste le travail confié
memory_write_title = Enregistrer un souvenir
memory_write_now = Enregistre un souvenir
memory_accept_title = Accepter une modification de souvenir
memory_accept_now = Accepte une modification proposée pour un souvenir
memory_keep_title = Garder un souvenir tel quel
memory_keep_now = Garde un souvenir tel quel
memory_update_title = Mettre à jour un souvenir
memory_update_now = Met à jour un souvenir
memory_archive_title = Archiver un souvenir
memory_archive_now = Archive un souvenir
memory_merge_title = Fusionner des souvenirs
memory_merge_now = Fusionne des souvenirs
memory_read_title = Consulter des souvenirs
memory_read_now = Consulte des souvenirs
memory_other_title = Gérer des souvenirs
memory_other_now = Gère des souvenirs
note_read_title = Lire des notes
note_read_now = Lit des notes
note_update_title = Mettre à jour une note
note_update_now = Met à jour une note
note_dismiss_title = Écarter des notes
note_dismiss_now = Écarte des notes
note_write_title = Écrire une note
note_write_now = Écrit une note
command_check_title = Vérifier une commande
command_check_now = Vérifie une commande en arrière-plan
command_wait_title = Suivre une commande
command_wait_now = Suit une commande en arrière-plan
command_stop_title = Arrêter une commande
command_stop_now = Arrête une commande en arrière-plan
room_post_title = Écrire dans un salon
room_post_now = Écrit dans un salon
room_urgent_title = Urgent · Écrire dans un salon
room_urgent_now = Écrit dans un salon
room_create_title = Créer un salon
room_create_now = Crée un salon
room_invite_title = Inviter un Fonso dans un salon
room_invite_now = Invite un Fonso dans un salon
room_join_title = Rejoindre un salon
room_join_now = Rejoint un salon
room_leave_title = Quitter un salon
room_leave_now = Gère les salons
room_close_title = Clore un salon
room_close_now = Clôt un salon
room_mute_title = Couper les notifications
room_mute_now = Coupe les notifications d’un salon
room_unmute_title = Rétablir les notifications
room_unmute_now = Rétablit les notifications d’un salon
room_list_title = Lister les salons
room_list_now = Liste les salons
room_read_title = Lire un salon
room_read_now = Lit un salon
ask_updated_title = Mettre à jour la question
ask_updated_now = Met à jour la question
ask_closed_title = Clore la question
ask_closed_now = Clôt la question
ask_listed_title = Lister les questions
ask_listed_now = Liste les questions
ask_read_title = Lire une question
ask_read_now = Lit une question
read_symbol_title = Lire un symbole
read_symbol_now = Lit un symbole
read_history_title = Lire l’historique ancien
read_history_now = Lit l’historique ancien
board_read_title = Lire le tableau
board_read_now = Lit le tableau
board_update_title = Mettre à jour le tableau
board_update_now = Met à jour le tableau
program_more_title = Lire la suite du résultat d’un programme
program_more_now = Lit la suite du résultat d’un programme
program_run_title = Exécuter un programme
program_run_now = Exécute un programme
reminder_title = Programmer un rappel
reminder_now = Programme un rappel
notice_send_title = Envoyer un avis
notice_send_now = Envoie un avis
how_to_title = Consulter un mode d’emploi
how_to_now = Consulte un mode d’emploi
message_discard_title = Écarter un message
message_discard_now = Écarte un message
messages_read_title = Lire des messages
messages_read_now = Lit des messages
fonsos_list_title = Lister les Fonsos
fonsos_list_now = Liste les Fonsos
panel_list_title = Lister les consultations
panel_list_now = Liste les consultations
panel_read_title = Lire une consultation
panel_read_now = Lit une consultation
panel_pause_title = Mettre en pause une consultation
panel_pause_now = Met en pause une consultation
panel_resume_title = Reprendre une consultation
panel_resume_now = Reprend une consultation
panel_stop_title = Arrêter une consultation
panel_stop_now = Arrête une consultation
panel_ask_title = Lancer une consultation
panel_ask_now = Lance une consultation
read_files_did = { $count ->
    [one] { $count } fichier lu
    [many] { $count } de fichiers lus
   *[other] { $count } fichiers lus
}
edit_files_did = { $count ->
    [one] { $count } fichier modifié
    [many] { $count } de fichiers modifiés
   *[other] { $count } fichiers modifiés
}
write_files_did = { $count ->
    [one] { $count } fichier écrit
    [many] { $count } de fichiers écrits
   *[other] { $count } fichiers écrits
}
run_commands_did = { $count ->
    [one] { $count } commande exécutée
    [many] { $count } de commandes exécutées
   *[other] { $count } commandes exécutées
}
search_did = { $count ->
    [one] { $count } recherche
    [many] { $count } de recherches
   *[other] { $count } recherches
}
search_web_did = { $count ->
    [one] { $count } recherche sur le Web
    [many] { $count } de recherches sur le Web
   *[other] { $count } recherches sur le Web
}
use_computer_did = { $count ->
    [1] Ordinateur utilisé
    [many] Ordinateur utilisé { $count } de fois
   *[other] Ordinateur utilisé { $count } fois
}
use_browser_did = { $count ->
    [1] Navigateur utilisé
    [many] Navigateur utilisé { $count } de fois
   *[other] Navigateur utilisé { $count } fois
}
board_read_did = { $count ->
    [1] Tableau lu
    [many] Tableau lu { $count } de fois
   *[other] Tableau lu { $count } fois
}
board_update_did = { $count ->
    [1] Tableau mis à jour
    [many] Tableau mis à jour { $count } de fois
   *[other] Tableau mis à jour { $count } fois
}
room_post_did = { $count ->
    [one] Messages écrits dans { $count } salon
    [many] Messages écrits dans { $count } de salons
   *[other] Messages écrits dans { $count } salons
}
rooms_manage_did = Salons gérés
room_read_did = { $count ->
    [one] { $count } salon lu
    [many] { $count } de salons lus
   *[other] { $count } salons lus
}
ask_made_did = { $count ->
    [one] { $count } question posée
    [many] { $count } de questions posées
   *[other] { $count } questions posées
}
ask_updated_did = { $count ->
    [one] { $count } question mise à jour
    [many] { $count } de questions mises à jour
   *[other] { $count } questions mises à jour
}
work_run_did = { $count ->
    [one] { $count } agent auxiliaire démarré
    [many] { $count } d’agents auxiliaires démarrés
   *[other] { $count } agents auxiliaires démarrés
}
work_other_did = Agents auxiliaires gérés
sidekick_did = { $count ->
    [1] Sidekick interrogé
    [many] Sidekick interrogé { $count } de fois
   *[other] Sidekick interrogé { $count } fois
}
outputs_stamp_did = Anciens résultats marqués à retirer
memory_write_did = { $count ->
    [one] { $count } souvenir enregistré
    [many] { $count } de souvenirs enregistrés
   *[other] { $count } souvenirs enregistrés
}
memory_update_did = { $count ->
    [one] { $count } souvenir mis à jour
    [many] { $count } de souvenirs mis à jour
   *[other] { $count } souvenirs mis à jour
}
memory_archive_did = { $count ->
    [one] { $count } souvenir archivé
    [many] { $count } de souvenirs archivés
   *[other] { $count } souvenirs archivés
}
memory_accept_did = { $count ->
    [one] { $count } modification de souvenir acceptée
    [many] { $count } de modifications de souvenirs acceptées
   *[other] { $count } modifications de souvenirs acceptées
}
memory_keep_did = { $count ->
    [one] { $count } souvenir gardé tel quel
    [many] { $count } de souvenirs gardés tels quels
   *[other] { $count } souvenirs gardés tels quels
}
memory_merge_did = Souvenirs fusionnés
memory_read_did = Souvenirs consultés
memory_other_did = Souvenirs gérés
command_wait_did = { $count ->
    [one] { $count } commande suivie
    [many] { $count } de commandes suivies
   *[other] { $count } commandes suivies
}
command_stop_did = { $count ->
    [one] { $count } commande arrêtée
    [many] { $count } de commandes arrêtées
   *[other] { $count } commandes arrêtées
}
program_more_did = { $count ->
    [one] { $count } partie de résultat lue
    [many] { $count } de parties de résultat lues
   *[other] { $count } parties de résultat lues
}
program_run_did = { $count ->
    [one] { $count } programme exécuté
    [many] { $count } de programmes exécutés
   *[other] { $count } programmes exécutés
}
reminder_did = { $count ->
    [one] { $count } rappel programmé
    [many] { $count } de rappels programmés
   *[other] { $count } rappels programmés
}
automation_did = Automatisations gérées
notice_send_did = { $count ->
    [one] { $count } avis envoyé
    [many] { $count } d’avis envoyés
   *[other] { $count } avis envoyés
}
pm_send_did = { $count ->
    [one] { $count } message privé envoyé
    [many] { $count } de messages privés envoyés
   *[other] { $count } messages privés envoyés
}
generic_calls_did = { $count ->
    [one] { $count } appel d’outil effectué
    [many] { $count } d’appels d’outils effectués
   *[other] { $count } appels d’outils effectués
}
read_file_title = { $file }
read_file_now = Lit { $file }
edit_file_title = { $file }
edit_file_now = Modifie { $file }
write_file_title = { $file }
write_file_now = Écrit { $file }
patch_title = Modifier des fichiers
patch_now = Modifie des fichiers
patch_many_title = { $count ->
    [one] { $count } fichier
    [many] { $count } de fichiers
   *[other] { $count } fichiers
}
patch_many_now = { $count ->
    [one] Modifie { $count } fichier
    [many] Modifie { $count } de fichiers
   *[other] Modifie { $count } fichiers
}
read_lines = { $to ->
    [missing] dès la ligne { NUMBER($from) }
   *[other] lignes { NUMBER($from) }–{ NUMBER($to) }
}
search_now = Cherche { $query }
web_search_title = Chercher sur le Web
web_search_now = Cherche sur le Web
research_title = Faire une recherche
research_now = Interroge Sidekick
research_tasks = { $count ->
    [one] { $count } tâche
    [many] { $count } de tâches
   *[other] { $count } tâches
}
board_changes = { $count ->
    [one] { $count } modification
    [many] { $count } de modifications
   *[other] { $count } modifications
}
outputs_stamp_count = { $count ->
    [one] { $count } résultat
    [many] { $count } de résultats
   *[other] { $count } résultats
}
outputs_stamp_title = Marquer d’anciens résultats
outputs_stamp_now = Marque d’anciens résultats à retirer
ask_person_title = Vous poser une question
ask_person_now = Vous pose une question
ask_fonso_title = { $recipient ->
    [missing] Poser une question à son Fonso
   *[other] Poser une question à { $recipient }
}
ask_fonso_now = { $recipient ->
    [missing] Pose une question à son Fonso
   *[other] Pose une question à { $recipient }
}
ask_person_replied_title = Répondre à votre note sur la question
ask_person_replied_now = Répond à votre note sur la question
ask_fonso_replied_title = { $recipient ->
    [missing] Répondre à la note de son Fonso
   *[other] Répondre à la note du Fonso { $recipient }
}
ask_fonso_replied_now = { $recipient ->
    [missing] Répond à la note de son Fonso
   *[other] Répond à la note du Fonso { $recipient }
}
computer_read_title = Lire une fenêtre
computer_read_now = Lit le contenu d’une fenêtre
computer_press_title = Cliquer
computer_type_title = Saisir du texte
computer_keys_title = Appuyer sur des touches
computer_move_title = Déplacer le pointeur
computer_drag_title = Glisser
computer_scroll_title = Faire défiler
computer_wait_title = Attendre
computer_list_title = Lister les applications
computer_open_title = Ouvrir une application
computer_now = Utilise l’ordinateur
browser_now = Utilise le navigateur
automation_title = Automatisation : { $action }
automation_now = Gère les automatisations
unknown_tool_now = Appelle l’outil { $tool }
unseen_tool_now = Utilise l’outil { $tool }
unknown_tool_did = { $count ->
    [1] Outil { $tool } appelé
    [many] Outil { $tool } appelé { $count } de fois
   *[other] Outil { $tool } appelé { $count } fois
}
trace_symbol_now = Suit { $symbol } dans le code
search_pattern_now = Cherche { $pattern }
answer_review_now = Répond à une note
name_missing = un Fonso
write_fonso_now = { $recipient ->
    [missing] Écrit à un autre Fonso
   *[other] Écrit à { $recipient }
}
write_session_now = Écrit dans une autre discussion
write_person_now = Vous écrit
ask_question_now = Pose une question
ask_another_fonso_now = Pose une question à un autre Fonso
run_command_now = Exécute une commande
read_some_file_now = Lit un fichier
edit_some_file_now = Modifie un fichier
write_some_file_now = Écrit un fichier
search_files_now = Cherche dans des fichiers
find_files_now = Cherche des fichiers
search_history_now = Cherche dans l’historique ancien
search_public_code_now = Cherche dans du code public
trace_code_now = Examine les liens entre les parties du code
replace_code_now = Remplace du code
delete_files_now = Supprime des fichiers
move_file_now = Déplace un fichier
saved_edits_now = Gère des versions enregistrées de fichiers
write_program_now = Saisit du texte dans un programme en cours d’exécution
team_now = Gère l’équipe de Fonsos
keep_context_now = Choisit ce qu’il faut garder à l’esprit
github_read_now = Lit du contenu sur GitHub
github_now = Travaille sur GitHub
meeting_now = Gère une réunion
meeting_follow_now = Suit une réunion

unwritten_command = Commande…
unwritten_file_change = Modification de fichier…
unwritten_file = Fichier…
unwritten_search = Recherche…
unwritten_research = Recherche…
unwritten_worker = Agent auxiliaire…
unwritten_board = Tableau…
unwritten_memory = Souvenirs…
unwritten_note = Note…
unwritten_room = Salon…
unwritten_messages = Messages…
unwritten_question = Question…
unwritten_computer = Ordinateur…
unwritten_browser = Navigateur…
unwritten_program = Programme…
unwritten_automation = Automatisation…
unwritten_panel = Consultation…
unwritten_review = Relecture…

board_now = Travaille sur le tableau
notes_now = Travaille sur des notes
rooms_now = Gère les salons
panel_now = Travaille sur une consultation
review_now = Travaille sur une relecture
