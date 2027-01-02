a_computer = un autre ordinateur
a_computer_first = Un autre ordinateur
a_fonso = un autre Fonso
a_fonso_first = Un autre Fonso

mail = E-mail
addresses = { $count ->
    [one] { $count } adresse
    [many] { $count } d’adresses
   *[other] { $count } adresses
}
none_assigned = Aucune adresse attribuée
only_assigned = Seulement les adresses de la page « E-mail »

told = { $fonso } reçoit des avis sur les nouveaux e-mails envoyés à ces adresses et peut les lire.
assign_address = Attribuer une adresse…
assign_address_title = Attribuer une adresse
reading = Lecture des adresses…
read_failed = Impossible de lire les adresses pour le moment.
try_again = Réessayer
not_checked_since = Pas de vérification depuis : { $at }
at_most_addresses = { $count ->
    [one] { $count } adresse au maximum.
    [many] { $count } d’adresses au maximum.
   *[other] { $count } adresses au maximum.
}

rule_all = Tous les nouveaux e-mails
rule_from = De { $from }
rule_subject = « { $subject } » dans l’objet
rule_both = De { $from }, « { $subject } » dans l’objet
last_checked = Dernière vérification : { $at }
less_often = Alfonso vérifie moins souvent quand cette boîte de réception reçoit beaucoup d’e-mails.

unknown = Cette adresse ne peut pas être vérifiée pour le moment.
starting = Les vérifications n’ont pas encore commencé.
mail_closed = L’app Mail est fermée sur { $computer }. Ouvrez-la sur cet ordinateur pour qu’elle relève les nouveaux e-mails.
sign_in_again = Google vous demande de vous reconnecter sur { $computer }.
mail_lost_account = Mail ne propose plus cette adresse sur { $computer }. Vérifiez le compte dans Mail.
gmail_gone = Gmail n’est plus connecté.
limit_reached = La limite quotidienne de Google est atteinte.
limit_reached_today = La limite quotidienne de Google est atteinte. Alfonso vérifiera à nouveau aujourd’hui à { $time }.
limit_reached_tomorrow = La limite quotidienne de Google est atteinte. Alfonso vérifiera à nouveau demain à { $time }.
limit_reached_later = La limite quotidienne de Google est atteinte. Prochaine vérification d’Alfonso : { $at }.
cant_reach = Alfonso ne peut pas joindre { $computer } pour vérifier les e-mails.
not_answering = { $computer } ne répond pas. Alfonso utilise cet ordinateur pour vérifier cette adresse.
missed = Alfonso a peut-être manqué des e-mails.
missed_between = Alfonso a peut-être manqué des e-mails pendant cette période : { $from } – { $to }.
elsewhere_now_gmail = { $fonso } travaille maintenant sur { $works }. Ces e-mails se trouvent uniquement dans Gmail sur { $computer }.
elsewhere_now_apple = { $fonso } travaille maintenant sur { $works }. Ces e-mails se trouvent uniquement dans Mail sur { $computer }.
not_allowed = Sur { $computer }, macOS n’autorise pas encore la lecture des e-mails. Donnez cette autorisation dans Alfonso sur cet ordinateur.
not_allowed_here = macOS n’a pas encore autorisé la lecture des e-mails de cet ordinateur.
denied_here = macOS ne l’autorise pas. Dans « Réglages Système » → « Confidentialité et sécurité » → « Automatisation », activez « Mail » sous « { -browser-and-computer-use } ».
too_old = Mettez CortexKit à jour sur { $computer } pour qu’Alfonso puisse vérifier les e-mails envoyés à cette adresse.
clock_wrong = L’heure est fausse sur { $computer }. Réglez-la pour qu’Alfonso puisse vérifier ces e-mails.

pending = En attente de confirmation.
pending_off = En attente. Allumez { $computers } pour terminer.
pending_update = En attente. Mettez CortexKit à jour sur { $computers } pour terminer.
pending_confirmation = { $count ->
    [one] En attente. { $computers } va le confirmer dans un instant.
   *[other] En attente. { $computers } vont le confirmer dans un instant.
}

limit_unreachable = { $count ->
    [one] Alfonso ne peut pas joindre { $computers }. Tant que cet ordinateur n’a pas confirmé la restriction d’accès, { $fonso } pourrait encore y lire des boîtes mail entières.
   *[other] Alfonso ne peut pas joindre { $computers }. Tant que ces ordinateurs n’ont pas confirmé la restriction d’accès, { $fonso } pourrait encore y lire des boîtes mail entières.
}
limit_update = { $count ->
    [one] CortexKit doit être mis à jour sur { $computers }. Tant que cet ordinateur n’a pas confirmé la restriction d’accès, { $fonso } pourrait encore y lire des boîtes mail entières.
   *[other] CortexKit doit être mis à jour sur { $computers }. Tant que ces ordinateurs n’ont pas confirmé la restriction d’accès, { $fonso } pourrait encore y lire des boîtes mail entières.
}
limit_confirmation = { $count ->
    [one] { $computers } n’a pas encore confirmé la restriction d’accès. D’ici là, { $fonso } pourrait encore y lire des boîtes mail entières.
   *[other] { $computers } n’ont pas encore confirmé la restriction d’accès. D’ici là, { $fonso } pourrait encore y lire des boîtes mail entières.
}

sign_in = Se connecter…
connect_gmail_again = Reconnecter Gmail…
open_gmail = Ouvrir Gmail
checked = J’ai vérifié
open_mail = Ouvrir Mail
turn_on = Activer…
open_system_settings = Ouvrir les Réglages Système…

search = Rechercher des adresses
no_match = Aucune adresse ne correspond
reading_addresses = Lecture des adresses…
has_it = { $fonso } l’a déjà
gets_it_now = Les avis de nouveaux e-mails vont à { $fonso }
use_gmail = Utilisez celle de Gmail
use_home = Utilisez celle qui est sur { $computer }
twice = Deux comptes dans Mail sur { $computer }
elsewhere_gmail = { $fonso } travaille sur { $works }. Ces e-mails se trouvent uniquement dans Gmail sur { $computer }.
elsewhere_apple = { $fonso } travaille sur { $works }. Ces e-mails se trouvent uniquement dans Mail sur { $computer }.
pick_mail_closed = L’app Mail est fermée sur { $computer }
pick_not_readable = Impossible de lire cette adresse
pick_unreachable = Impossible de joindre { $computer }
pick_too_old = Mettez CortexKit à jour sur { $computer }
pick_not_yet = Arrivera avec une version ultérieure
pick_unknown = Impossible de vérifier cette adresse
account_on = { $account } · { $computer }

pick_not_answering = { $count ->
    [one] { $computers } ne répond pas. Ses adresses ne sont donc pas dans la liste.
   *[other] { $computers } ne répondent pas. Leurs adresses ne sont donc pas dans la liste.
}
pick_closed_there = { $count ->
    [one] L’app Mail est fermée sur { $computers }. Les adresses de cet ordinateur ne sont donc pas dans la liste. Ouvrez-y Mail.
   *[other] L’app Mail est fermée sur { $computers }. Les adresses de ces ordinateurs ne sont donc pas dans la liste. Ouvrez-y Mail.
}
pick_not_allowed_there = { $count ->
    [one] Sur { $computers }, macOS n’autorise pas encore la lecture des e-mails. Donnez cette autorisation dans Alfonso sur cet ordinateur.
   *[other] Sur { $computers }, macOS n’autorise pas encore la lecture des e-mails. Donnez cette autorisation dans Alfonso sur ces ordinateurs.
}
pick_incomplete = Alfonso n’a pas pu vérifier les adresses sur { $computers }.
twice_two = Sur { $computer }, Mail a deux comptes nommés « { $name } » avec cette adresse. Donnez un autre nom à l’un d’eux dans Mail, puis choisissez-le ici.
twice_many = { $count ->
    [one] Sur { $computer }, Mail a { $count } compte nommé « { $name } » avec cette adresse. Donnez un autre nom à l’un d’eux dans Mail, puis choisissez-le ici.
    [many] Sur { $computer }, Mail a { $count } de comptes nommés « { $name } » avec cette adresse. Donnez un autre nom à l’un d’eux dans Mail, puis choisissez-le ici.
   *[other] Sur { $computer }, Mail a { $count } comptes nommés « { $name } » avec cette adresse. Donnez un autre nom à l’un d’eux dans Mail, puis choisissez-le ici.
}
twice_other = Sur { $computer }, Mail a plusieurs comptes avec cette adresse. Donnez un autre nom à l’un d’eux dans Mail, puis choisissez-le ici.
home_unknown = Alfonso ne sait pas sur quel ordinateur { $fonso } travaille. Aucune adresse ne peut donc être attribuée pour le moment.
connect_account = Connecter un compte de messagerie…
add_there = Pour Apple Mail, ajoutez le compte dans Mail sur { $computer }.

assign_to = Attribuer à { $fonso }
receiving = E-mails entrants
what_counts = Quels e-mails comptent ?
from = De
subject = L’objet contient
add_address = Ajouter une adresse
add_rule = Ajouter une règle
remove_rule = Retirer cette règle, { $field }
remove_address = Retirer { $address }
invalid_from = Saisissez une seule adresse e-mail, de 100 caractères au maximum.
at_most_characters = { $count ->
    [one] { $count } caractère au maximum.
    [many] { $count } de caractères au maximum.
   *[other] { $count } caractères au maximum.
}
refused_from = « De » contient une adresse qui n’a pas été acceptée.

means_all = Quand Alfonso trouve un nouvel e-mail envoyé à cette adresse, { $fonso } reçoit un avis et peut le lire. Les pièces jointes ne sont pas incluses.
means_subject = Quand Alfonso trouve un nouvel e-mail envoyé à cette adresse avec « { $subject } » dans l’objet, { $fonso } reçoit un avis et peut le lire. Cette règle ne signale pas les autres e-mails envoyés à cette adresse et ne permet pas de les lire. Les pièces jointes ne sont pas incluses.
means_from = Quand Alfonso trouve un nouvel e-mail de { $from } envoyé à cette adresse, { $fonso } reçoit un avis et peut le lire. Cette règle ne signale pas les autres e-mails envoyés à cette adresse et ne permet pas de les lire. Les pièces jointes ne sont pas incluses.
means_both = Quand Alfonso trouve un nouvel e-mail de { $from } envoyé à cette adresse avec « { $subject } » dans l’objet, { $fonso } reçoit un avis et peut le lire. Cette règle ne signale pas les autres e-mails envoyés à cette adresse et ne permet pas de les lire. Les pièces jointes ne sont pas incluses.
only_while_open = Alfonso ne vérifie que lorsque Mail est ouvert sur { $computer } et peut donc manquer des e-mails.

moves_from = { $owner ->
    [unnamed] Alfonso signale actuellement ces e-mails à un autre Fonso. Si vous réattribuez l’adresse, ce Fonso n’en sera plus informé et ne pourra plus les ouvrir. Ce qui est déjà dans ses discussions y reste.
   *[other] Alfonso signale actuellement ces e-mails à { $owner }. Si vous réattribuez l’adresse, { $owner } ne recevra plus d’avis à leur sujet et ne pourra plus les ouvrir. Ce qui est déjà dans ses discussions y reste.
}
limits_gmail = Avec les outils Gmail, { $fonso } ne pourra accéder qu’aux e-mails attribués. Cela vaut pour tous les comptes.
limits_apple = Avec les outils Apple Mail, { $fonso } ne pourra accéder qu’aux e-mails attribués. Cela vaut pour tous les comptes.
limits_both = Avec les outils Gmail et Apple Mail, { $fonso } ne pourra accéder qu’aux e-mails attribués. Cela vaut pour tous les comptes.
limits_not = { $fonso ->
    [unnamed] Cela ne limite pas le navigateur, les fichiers, les commandes ni les serveurs que vous avez ajoutés vous-même. Les e-mails déjà présents dans les discussions de ce Fonso y restent.
   *[other] Cela ne limite pas le navigateur, les fichiers, les commandes ni les serveurs que vous avez ajoutés vous-même. Les e-mails déjà présents dans les discussions du Fonso { $fonso } y restent.
}
limit_starts_today = La restriction d’accès prend effet aujourd’hui à { $time }.
limit_starts_tomorrow = La restriction d’accès prend effet demain à { $time }.
limit_starts_later = Début de la restriction d’accès : { $at }.
also_on = Cela change aussi l’accès sur { $computers }.
wider = La règle élargie s’applique aux e-mails qui arrivent après l’enregistrement.

assign = Attribuer
limit_and_assign = Limiter l’accès et attribuer
move_to = Réattribuer à { $fonso }
save = Enregistrer
scroll_to_assign = Descendre pour attribuer
scroll_to_move = Descendre pour réattribuer
scroll_to_save = Descendre pour enregistrer
verify = Confirmez que c’est vous
unassign_ask = Retirer l’attribution…

unassign_title = Retirer l’attribution de { $address } ?
unassign_text = { $fonso } ne recevra plus d’avis sur les e-mails envoyés à cette adresse et ne pourra plus les ouvrir. Ce qui est déjà dans ses discussions y reste. Son accès à toute la boîte mail ne sera pas rétabli automatiquement.
hears_later = { $computer } l’apprendra à sa prochaine connexion.
unassign = Retirer l’attribution
cancel = Annuler

changing = Modification en cours…
uncertain = Cette modification n’a peut-être pas été faite. Alfonso vérifie.
result_unknown = Alfonso ne sait pas si cette modification a été faite.
check_again = Vérifier à nouveau
taken = { $fonso } a maintenant cette adresse.
changed = Quelque chose a changé. Vérifiez-le avant de réessayer.
review_ended = Cela a pris trop de temps, rien n’a donc été modifié. Vérifiez et réessayez.
not_verified = Votre identité n’a pas été confirmée. Rien n’a changé.
refused_unreachable = Alfonso ne peut pas joindre { $computer }.
cant_reach_others = { $computer } ne peut pas joindre vos autres ordinateurs pour le moment. Rien n’a donc été modifié. Réessayez plus tard.
refused_too_old = Mettez CortexKit à jour sur { $computer } pour faire cette modification. Si vous n’avez plus cet ordinateur, retirez-le sous « Ordinateurs ».
refused = La modification n’a pas pu être faite.
address_changed = Cette adresse a changé pendant que vous la modifiiez.
assignment_changed = Cette attribution a changé pendant que vous la modifiiez.
assignment_ended = Cette attribution a pris fin pendant que vous la modifiiez.

help_recipient = Cette adresse doit se trouver dans « À » ou « Cc ».
help_from = L’information dans le champ « De » vient de l’e-mail lui-même. Elle ne prouve pas qui a écrit le message.
help_subject = La règle « L’objet contient » ne vérifie pas le corps du message.
help_quotes = Un e-mail peut en citer de plus anciens. { $fonso } voit aussi ces citations.
help_moved = Un e-mail déplacé dans la boîte de réception peut compter comme nouveau. Un e-mail déplacé ailleurs avant le passage d’Alfonso peut être manqué.
help_google = Google ne donne pas accès à tous les e-mails.
help_tools = Ces règles concernent les outils de messagerie d’Alfonso, pas le navigateur, les fichiers, les commandes ni les serveurs que vous avez ajoutés vous-même.
