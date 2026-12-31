unreadable_part = Cette partie de la discussion ne peut pas être lue.
unsupported_part = Cette version d’Alfonso ne peut pas afficher ce contenu.
failed_no_reply = Échec, pas de réponse
# A divider where another AI model starts replying, not an instruction. $model is its unchanged name.
model_changed = Désormais : { $model }
stopped_without_part = Réponse arrêtée. Le modèle n’a pas reçu cette partie de la réponse.
stands_still = Aucun nouveau message n’arrive pour le moment. L’application réessaie.
cannot_reach_views = « { -chat-views } » est injoignable pour le moment.
views_not_running = « { -chat-views } » est à l’arrêt pour le moment.
computer_restoring = Restauration en cours : { $computer }. Vous pourrez continuer à écrire quand ce sera terminé.
update_computer = Mettez { -cortexkit } à jour sur { $computer } pour lire cette discussion.
moved = Ce Fonso se trouve maintenant sur un autre ordinateur, et cette application ne peut pas encore y lire sa discussion.
backup_restoring = Cette discussion est en cours de restauration depuis la sauvegarde.
program_not_running = « { $program } » est à l’arrêt pour le moment. La discussion reprendra dès que le programme sera de nouveau actif.
older_need_update = { $computer ->
     [here] Les messages plus anciens nécessitent une version plus récente de { -cortexkit }. Mettez { -cortexkit } à jour sur cet ordinateur pour les lire.
     [unnamed] Les messages plus anciens nécessitent une version plus récente de { -cortexkit }. Mettez { -cortexkit } à jour sur l’autre ordinateur pour les lire.
    *[other] Les messages plus anciens nécessitent une version plus récente de { -cortexkit }. Mettez { -cortexkit } à jour sur { $computer } pour les lire.
}
older_unavailable = Les messages plus anciens ne peuvent pas être affichés pour le moment.
chat_needs_update = { $computer ->
     [here] Cette discussion nécessite une version plus récente de { -cortexkit }. Mettez { -cortexkit } à jour sur cet ordinateur pour la lire.
     [unnamed] Cette discussion nécessite une version plus récente de { -cortexkit }. Mettez { -cortexkit } à jour sur l’autre ordinateur pour la lire.
    *[other] Cette discussion nécessite une version plus récente de { -cortexkit }. Mettez { -cortexkit } à jour sur { $computer } pour la lire.
}
send_sending = Envoi…
send_queued = En attente : partira quand { $recipient } aura terminé sa réponse
send_unconfirmed = Réception non confirmée
send_failed = Envoi impossible
withdraw_asking = Annulation de l’envoi…
withdraw_checking = Vérification : l’envoi a-t-il été annulé ?
withdraw_delivered = Trop tard : le message est déjà arrivé.
withdraw_removed = Envoi annulé
withdraw_unsupported = Dans cette discussion, l’envoi d’un message ne peut pas être annulé.
withdraw_unavailable = Le message est toujours en attente. Réessayez.
withdraw_not_saved = La modification n’a pas pu être enregistrée. Le message est toujours en attente.
edit_message = Modifier
delete_message = Supprimer
resend_message = Renvoyer
not_deleted = Non supprimé : { $reason }
program_switched_off = Le programme de cette discussion a été désactivé.
account_limited = Les comptes d’IA de ce Fonso avaient atteint leur limite au moment de répondre.
no_chosen_account = Aucun compte d’IA n’a pu être choisi pour ce Fonso au moment de répondre.
account_busy = Le compte d’IA de ce Fonso était occupé par d’autres réponses à ce moment-là.
no_allowed_account = Aucun compte d’IA n’est autorisé pour ce Fonso.
not_checked = Une partie de { -cortexkit } n’a pas pu vérifier votre message.
vault_unreachable = Le « { -credential-vault } » de l’ordinateur du Fonso n’a pas pu être joint.
attachment_unreadable = Le programme hôte du Fonso ne peut pas lire un fichier de ce message.
host_setup = Le programme hôte du Fonso n’est pas configuré correctement.
host_version = La version du programme hôte du Fonso n’est pas prise en charge.
host_policy = Une règle du programme hôte du Fonso n’autorise pas ce message.
host_handover = Le programme hôte de ce Fonso n’est pas revenu à temps.
runner_restarting = Ce Fonso redémarrait et n’est pas revenu à temps.
session_moving = Ce Fonso changeait encore d’ordinateur ou de programme.
message_withdrawn = Le message n’est pas parvenu à ce Fonso : son envoi a été annulé.
message_superseded = Un autre message l’a remplacé.
message_expired = Délai dépassé : le message n’a pas été remis.
steering_expired = La réponse a pris fin avant que le message puisse lui être transmis.
session_ended = Le message n’a pas été remis : la discussion avait déjà pris fin.
file_gone = Un fichier qui l’accompagnait n’est plus là.
from_your_call = Issu de votre appel
said_on_call = Dit pendant un appel
on_ask = Sur une question
form_answered = Réponses données : { NUMBER($answered) } sur { NUMBER($total) }
ask_name_missing = Une question
ask_filed = Posée
ask_part_count = { $count ->
    [one] { NUMBER($count) } question
    [many] { NUMBER($count) } de questions
   *[other] { NUMBER($count) } questions
}
another_session = Une autre discussion
ask_not_filed = Non enregistrée
sender_unknown = Inconnu
mail_arrived = { $count ->
    [one] { NUMBER($count) } nouveau courriel pour { $address }
    *[other] { NUMBER($count) } nouveaux courriels pour { $address }
}

room_posts = { $count ->
    [one] { NUMBER($count) } message
    [many] { NUMBER($count) } de messages
   *[other] { NUMBER($count) } messages
}
ask_no_answer = Pas de réponse
ask_default_applied = La réponse par défaut a été appliquée.
elapsed_so_far = déjà { $duration }
command_printed = A affiché « { $output } »
watch_matched = Texte attendu détecté
still_running = Toujours en cours
command_ended = Terminée
notice_sent = A envoyé un avis
command_exit = Code de sortie { $code }
file_size_bytes = { $number } o
file_size_kilobytes = { $number } Ko
file_size_megabytes = { $number } Mo
worker_running = En cours
worker_pending = En attente
worker_failed = Échec
worker_stopped = Arrêté
