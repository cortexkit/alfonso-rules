question = Retirer { $name } de votre compte ?
for_whom = Pour un ordinateur que vous avez perdu, vendu ou donné.
added_on = Cet ordinateur a été ajouté à votre compte après autorisation sur « { $by } ».
added_elsewhere = Cet ordinateur a été ajouté à votre compte après autorisation sur un autre appareil.

loses = Ce qui est perdu
loses_place = Sa place dans votre compte
loses_connection = Sa connexion à vos autres ordinateurs et téléphones

stays = Ce qui reste dessus
stays_files = Ses fichiers, ainsi que les clés et les mots de passe synchronisés avec lui. Changez ces clés et mots de passe ensuite.
stays_backup = S’il utilisait votre sauvegarde dans le cloud, il pourrait encore lire vos sauvegardes.

fonsos_one = { $first }. Ce Fonso travaille sur cet ordinateur et n’apparaîtra plus dans cette application.
fonsos_two = { $first } et { $second }. Ils travaillent sur cet ordinateur et n’apparaîtront plus dans cette application.
fonsos_three = { $first }, { $second } et { $third }. Ils travaillent sur cet ordinateur et n’apparaîtront plus dans cette application.
fonsos_more = { $first }, { $second } et { NUMBER($count) } autres. Ils travaillent sur cet ordinateur et n’apparaîtront plus dans cette application.

lost = Ce que vous perdrez si vous le retirez

last_approver = Après cela, aucun de vos appareils ne pourra en approuver un nouveau.
unreached = Votre compte n’a pas répondu. Rien ne peut donc être retiré pour l’instant.
changed = Quelque chose a changé dans votre compte. Relisez la question.
too_late = Cela a pris trop de temps. Rien n’a donc été retiré. Vous pouvez toujours le faire.
no_passcode = Ce téléphone n’a pas de code et ne peut donc pas confirmer que c’est vous. Définissez-en d’abord un dans Réglages.
no_screen_lock = Ce téléphone n’a pas de verrouillage de l’écran et ne peut donc pas confirmer que c’est vous. Définissez-en d’abord un dans les paramètres.
remove = Retirer
keep = Garder
try_again = Réessayer
close = Fermer
done = Terminé

removed_title = { $name } a été retiré de votre compte
removed_text = Sa connexion à vos autres appareils a pris fin.
removed_text_later = Sa connexion à vos autres appareils a pris fin. Ceux qui sont éteints l’apprendront lors de leur prochaine connexion.

entry_title = La connexion de { $name } a été retirée
entry_text = Son autre entrée est peut-être encore dans votre compte. Vérifiez avec « ck account » sur un ordinateur.
gone_title = { $name } n’est plus dans cette liste

unknown_title = On ignore si { $name } a été retiré
unknown_text = Votre compte n’a pas répondu. Réessayez : le retrait ne peut pas avoir lieu deux fois.

refused_title = { $name } n’a pas été retiré
refused = Votre compte a refusé.
not_allowed_title = Ce téléphone ne peut pas le retirer
not_allowed_text = Pour retirer un téléphone, utilisez l’un de vos ordinateurs.
too_many = Il y a eu trop de tentatives. Réessayez plus tard.
no_key = Ce téléphone ne peut encore rien approuver pour votre compte.
phone_removed = Ce téléphone a été retiré de votre compte.

others = Autres connexions
others_text = Alfonso sur un ordinateur, ou une ancienne version de CortexKit, peut avoir sa propre connexion dans votre compte. N’en retirez une que si elle appartenait à { $name }.
others_remove = Retirer…

keys = Changez les clés et les mots de passe enregistrés sur l’ordinateur
keys_text = La personne qui a l’ordinateur pourrait les utiliser. Changez chaque élément auprès de l’entreprise qui vous l’a fourni, puis enregistrez le nouveau dans « Sessions et clés ».
keys_open = Ouvrir Sessions et clés

keys_more = { NUMBER($count) } de plus
keys_incomplete = Cette liste est peut-être incomplète. Vérifiez aussi vos autres ordinateurs.
list_open = Ouvrir la liste
list_title = Clés et mots de passe à changer
list_text = Ils étaient sur { $name }. La personne qui a l’ordinateur peut peut-être les utiliser. Changez chacun d’eux auprès de l’entreprise qui vous l’a fourni, puis enregistrez le nouveau dans « Sessions et clés ».
list_delete = Supprimer cette liste

row_changed = Changé
row_open = Pas encore changé

left = { $count ->
    [one] { $count } clé ou mot de passe à changer
    [many] { $count } de clés et mots de passe à changer
   *[other] { $count } clés et mots de passe à changer
}
left_from = { $count ->
   *[other] Enregistré sur { $name }.
}

kind_api_key = Clé API
kind_sign_in = Session
kind_fonso_key = Clé API pour les Fonsos
kind_login = Identifiants de site web
kind_password_on = Mot de passe sur { $name }
kind_password = Mot de passe sur un ordinateur

offer = Vous l’avez perdu, vendu ou donné ? Retirez-le aussi de votre compte. Sa connexion à vos autres appareils prendra fin.
offer_button = Retirer de votre compte…
offer_unpaired = Vous n’avez plus cet ordinateur ?
offer_unpaired_link = Le retirer de votre compte…
