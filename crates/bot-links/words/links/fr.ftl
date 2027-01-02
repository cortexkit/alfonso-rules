title = Liens de bots
not_linked = Pas encore connectés
below = Un bot a son propre nom. Avec une extension, { $fonso } travaille en votre nom.
silent_chats = Impossible de lire les données de Slack, Discord et Telegram pour le moment.
silent_one = Impossible de lire les données de { $place } pour le moment.
newer = Un élément de cette page nécessite une version plus récente d’Alfonso.

offer_github = { $fonso } peut y écrire sous son propre nom.
offer_github_as_you = Écrit depuis votre compte
offer_slack = { $fonso } répond dans votre espace de travail quand quelqu’un mentionne son bot
offer_discord = { $fonso } répond sur un serveur quand quelqu’un mentionne son bot
offer_telegram = { $fonso } répond quand vous écrivez à son bot
set_up_there = { $computer ->
    [unnamed] Configurez-le dans Alfonso, sur l’ordinateur du Fonso.
   *[other] Configurez-le dans Alfonso sur { $computer }.
}
vault_silent = « { -credential-vault } » ne répond pas pour le moment.

writes_as = { $count ->
    [one] Écrit en tant que { $login } dans { $count } dépôt
    [many] Écrit en tant que { $login } dans { $count } de dépôts
   *[other] Écrit en tant que { $login } dans { $count } dépôts
}
writes_unheard = Écrit en tant que { $login }, mais n’est pas encore informé des nouveaux commentaires
waits_for_answer = Son bot attend votre réponse
being_set_up = Son bot est en cours de configuration
unfinished = La configuration du bot n’est pas terminée
nowhere_to_write = { $login } ne peut encore écrire nulle part
switched_off = Son bot est désactivé
moves = Son bot déménage avec { $fonso }
needs_newer = Une version plus récente d’Alfonso est nécessaire pour afficher son état

in_workspace = { $fonso } dans l’espace de travail « { $workspace } »
in_your_workspace = { $fonso } dans votre espace de travail
on_servers = { $count ->
    [one] Sur { $count } serveur
    [many] Sur { $count } de serveurs
   *[other] Sur { $count } serveurs
}
connected = Connecté
only_you = { $bot } · vous êtes la seule personne à pouvoir écrire au bot
you_and = { $count ->
    [one] { $bot } · vous et { $count } personne pouvez écrire au bot
    [many] { $bot } · vous et { $count } de personnes pouvez écrire au bot
   *[other] { $bot } · vous et { $count } personnes pouvez écrire au bot
}
nobody = { $bot } · personne ne peut encore écrire au bot
others = { $count ->
    [one] { $bot } · { $count } personne peut écrire au bot
    [many] { $bot } · { $count } de personnes peuvent écrire au bot
   *[other] { $bot } · { $count } personnes peuvent écrire au bot
}

starting = Le bot est en cours de connexion
reconnecting = La connexion à { $service } a été interrompue. Elle est en cours de rétablissement.
service_unreachable = { $service } est injoignable pour le moment. Le bot se connectera de lui-même dès que possible.
bot_vault_silent = « { -credential-vault } » ne répond pas pour le moment. Le bot se connectera de lui-même dès que le coffre répondra.
connected_elsewhere = Un autre programme utilise le même jeton. Dès qu’il s’arrêtera, le bot se connectera de lui-même.
not_in_a_server = Il n’est encore sur aucun serveur
approval_in_slack = Le bot doit encore être installé dans Slack
message_content_off = Discord ne laisse pas encore le bot lire les messages. Activez « Message Content Intent » sur la page du bot.
create_unknown = Slack a peut-être déjà créé l’application. Cherchez-la dans Slack et supprimez-la là-bas. Retirez ensuite ce bot et connectez-le à nouveau.
token_refused = { $service } n’accepte plus le jeton du bot. Retirez le bot et connectez-le à nouveau.
token_missing = Le jeton du bot n’est plus dans votre coffre. Retirez le bot et connectez-le à nouveau.
fonso_gone = Le Fonso de ce bot n’est plus ici.
app_deleted = L’application du bot a été supprimée dans Slack. Retirez le bot et connectez-le à nouveau.
bot_stopped = Le bot s’est arrêté. S’il ne redémarre pas de lui-même, retirez-le et connectez-le à nouveau.
off_since_restore = Désactivé depuis la restauration
came_back = Le bot a été restauré à partir de votre sauvegarde et il est désactivé. Avant de l’activer, assurez-vous que l’ancien ordinateur n’utilise plus ce bot.

show_its_you = Montrez que c’est vous
people_wait = { $count ->
    [one] { $count } personne attend votre accord
    [many] { $count } de personnes attendent votre accord
   *[other] { $count } personnes attendent votre accord
}
answer_waits = Attend votre réponse
bots_off = { $count ->
    [1] Son bot sur { $service } est désactivé
    [many] { $count } de bots sont désactivés
   *[other] { $count } bots sont désactivés
}

who_can_write = Qui peut écrire à { $fonso } sur { $service }
nobody_yet = Personne ne peut encore y écrire à { $fonso }.
only_you_ask = Pour le moment, personne d’autre que vous ne peut faire de demande à { $fonso }, même si d’autres personnes sont autorisées ici.
name_you = { $name }, vous
unnamed_you = Vous
unnamed_person = Une personne sans nom visible
unnamed_person_within = une personne sans nom visible
somebody_on = Une personne sur { $service }
handle_and_name = { $handle } · { $name }
counts_as_yours = Pour { $fonso }, ce que vous y écrivez est une tâche que vous lui confiez. Votre accord ne vaut que dans Alfonso.
sees_its_you = { $fonso } voit que les messages viennent de vous.
allowed_since = Autorisation accordée le { DAY($at) }
allowed = Autorisation accordée
allowed_all_since = Autorisation pour tous vos Fonsos accordée le { DAY($at) }
allowed_all = Autorisation accordée pour tous vos Fonsos
wrote_today = A écrit à { $fonso } aujourd’hui et attend votre accord
wrote_yesterday = A écrit à { $fonso } hier et attend votre accord
wrote_on = A écrit à { $fonso } le { DAY($at) } et attend votre accord
wrote = A écrit à { $fonso } et attend votre accord
ignored = Personne ignorée
other_workspace = Vient de l’espace de travail Slack d’une autre entreprise
name_is_free = N’importe qui peut utiliser ce nom.
ignored_people = { $count ->
    [one] { $count } personne est ignorée
    [many] { $count } de personnes sont ignorées
   *[other] { $count } personnes sont ignorées
}
everybody_else = { $fonso } répond en anglais aux autres personnes que seules celles que vous autorisez peuvent lui faire des demandes. Vous répondez aux demandes qui nécessitent votre accord uniquement dans Alfonso, jamais sur { $service }.

request_comes = La demande arrive dans un instant.
go_on_there = { $computer ->
    [unnamed] Continuez dans Alfonso, sur l’ordinateur du Fonso.
   *[other] Continuez dans Alfonso sur { $computer }.
}
choose_there = { $computer ->
    [unnamed] Choisissez les dépôts dans Alfonso, sur l’ordinateur du Fonso.
   *[other] Choisissez les dépôts dans Alfonso sur { $computer }.
}
refused_declined = { $repository } : Vous ne l’avez pas autorisé.
refused_other_fonso = { $repository } : Un autre Fonso l’a déjà.
refused_expired = { $repository } : Personne n’a répondu à temps à la demande.
refused_for_good = { $repository } : Il ne peut plus être autorisé.
refused_now = { $repository } : Il ne peut pas être autorisé pour le moment.

connect_open = Connecter…
connect = Connecter
open_github = Ouvrir sur GitHub
open_service = Ouvrir { $service }
open_botfather = Ouvrir BotFather
choose_server = Choisir un serveur
go_on_in_slack = Continuer dans Slack
show_request = Afficher la demande
go_on = Continuer…
choose_repositories = Choisir des dépôts…
switch_on = Activer
this_is_me = C’est moi
not_me_open = Pas mon compte…
not_me = Pas mon compte
allow_for = Autoriser pour { $fonso }
allow_for_all = Autoriser pour tous mes Fonsos sur { $service }
ignore = Ignorer
remove = Retirer
remove_open = Retirer…
remove_bot_open = Retirer ce bot…
stop_open = Abandonner la configuration…
stop = Abandonner
give_open = Donner à un autre Fonso…
give_to = Donner à { $other }
cancel = Annuler
verify = Confirmez que c’est vous

connect_title = Connecter { $service }
make_telegram = Créez un bot dans Telegram
make_telegram_how = Écrivez-y « /newbot » à BotFather et donnez un nom au bot. Il vous répond avec un jeton.
make_discord = Créez un bot sur Discord
make_discord_how = Appuyez sur « New Application » et donnez-lui un nom. Sous « Bot », activez « Message Content Intent », puis appuyez sur « Reset Token ».
make_slack = Créez l’application dans Slack
make_slack_how = Les champs sont déjà remplis. Appuyez sur « Create », puis sur « Install to Workspace ».
easier_on_a_computer = C’est plus facile sur un ordinateur.
paste_token = Collez le jeton
paste_token_how = Il est conservé dans votre coffre. Aucun Fonso ne peut le lire.
paste_tokens = Collez les trois jetons
paste_tokens_how = Ils sont conservés dans votre coffre. Aucun Fonso ne peut les lire.
user_token = Jeton d’utilisateur
user_token_where = Sous « OAuth & Permissions », nommé « User OAuth Token ». Il commence par xoxp-.
bot_token = Jeton du bot
bot_token_where = Sous « OAuth & Permissions », nommé « Bot User OAuth Token ». Il commence par xoxb-.
app_token = Jeton de l’application
app_token_where = Celui-ci, vous le créez vous-même : sous « Basic Information », allez à « App-Level Tokens », appuyez sur « Generate Token and Scopes » et ajoutez « connections:write ». Il commence par xapp-.
choose_server_how = { $fonso } y répond quand quelqu’un mentionne son bot.
own_bot = Donnez à { $fonso } son propre bot dans l’espace de travail « { $workspace } »
own_bot_unnamed = Donnez à { $fonso } son propre bot dans votre espace de travail
show_me = Montrez que c’est vous
show_me_telegram = Alfonso ouvre la discussion avec { $fonso } dans Telegram. Appuyez sur « Start ». À partir de là, { $fonso } saura que les messages viennent de vous.
show_me_code = Envoyez ce code à { $fonso } par message privé sur { $service }.
code_until = Temps restant : { COUNTDOWN($until) }
now_you = Ce compte est désormais reconnu comme le vôtre : { $who }
workspace_refused = Slack n’accepte plus les jetons de votre espace de travail. Collez-en de nouveaux.

remove_bot_title = Retirer le bot de { $fonso } sur { $service } ?
remove_from_slack = Le bot quitte Slack et son jeton est supprimé. Plus personne ne pourra y écrire à { $fonso }.
remove_from_other = Le jeton du bot est supprimé sur tous vos ordinateurs. Plus personne ne pourra y écrire à { $fonso }. Le bot lui-même reste sur { $service } jusqu’à ce que vous l’y supprimiez.
remove_unclear = Plus personne ne pourra y écrire à { $fonso }. Si Slack a déjà créé l’application, elle y reste jusqu’à ce que vous la supprimiez.
remove_restored_slack = { $computer ->
    [here] Le bot sera retiré uniquement de cet ordinateur. Il continuera de répondre depuis l’ancien ordinateur si celui-ci l’utilise encore.
    [unnamed] Le bot sera retiré uniquement de l’ordinateur du Fonso. Il continuera de répondre depuis l’ancien ordinateur si celui-ci l’utilise encore.
   *[other] Le bot sera retiré uniquement de l’ordinateur { $computer }. Il continuera de répondre depuis l’ancien ordinateur si celui-ci l’utilise encore.
}
remove_restored_other = { $computer ->
    [here] Le bot sera retiré uniquement de cet ordinateur. Il continuera de répondre depuis l’ancien ordinateur si celui-ci l’utilise encore. Le jeton du bot reste dans « Sessions et clés ».
    [unnamed] Le bot sera retiré uniquement de l’ordinateur du Fonso. Il continuera de répondre depuis l’ancien ordinateur si celui-ci l’utilise encore. Le jeton du bot reste dans « Sessions et clés ».
   *[other] Le bot sera retiré uniquement de l’ordinateur { $computer }. Il continuera de répondre depuis l’ancien ordinateur si celui-ci l’utilise encore. Le jeton du bot reste dans « Sessions et clés ».
}
stop_title = Abandonner la configuration du bot de { $fonso } sur { $service } ?
stop_in_slack = Le bot quitte Slack et son jeton est supprimé.
stop_in_other = Le jeton du bot est supprimé sur tous vos ordinateurs. Le bot lui-même reste sur { $service } jusqu’à ce que vous l’y supprimiez.
not_me_title = Ce compte { $service } n’est pas le vôtre ?
not_me_text = Sur { $service }, aucun de vos Fonsos ne saura que les messages viennent de vous tant que vous n’aurez pas confirmé à nouveau quel compte est le vôtre. Ce qu’un Fonso a déjà commencé se poursuit.
allow_all_title = Autoriser pour tous vos Fonsos sur { $service } ?
allow_all_text = { $who } pourra confier des tâches à tous vos Fonsos qui ont un bot sur { $service }, y compris à ceux qui en auront un plus tard sur ce service.
remove_of_all_title = Retirer à { $who } le droit d’écrire à { $fonso } ?
remove_of_all_text = { $who } pourra toujours écrire à vos autres Fonsos qui ont déjà un bot sur { $service }, mais pas à ceux qui en auront un plus tard sur ce service.
give_title = Donner à { $other } le bot de { $fonso } sur { $service } ?
give_text = Les personnes autorisées uniquement pour { $fonso } ne pourront pas écrire à { $other } tant que vous ne les aurez pas autorisées à nouveau.

not_sent = La demande n’est pas parvenue à l’ordinateur, donc rien n’a changé.
no_answer = Aucune réponse n’est arrivée. Voici la situation actuelle.
started_goes_on = Ce qu’un Fonso a déjà commencé se poursuit.
erase_pending = Ne peut plus écrire à { $fonso }. Ce qui est enregistré sur { $who } sera supprimé dès que possible.
erase_pending_all = Ne peut plus écrire à vos Fonsos sur { $service }. Ce qui est enregistré sur { $who } sera supprimé dès que possible.
bot_gone_token_left = Le bot n’est plus là. Son jeton est encore dans « Sessions et clés ».
token_stays = Le jeton qui n’a pas été accepté est encore dans « Sessions et clés ».
token_may_stay = Le jeton qui n’a pas été accepté est peut-être encore dans « Sessions et clés ».

this_bot_goes = Le bot { $bot } sur { $service } sera aussi retiré.
bot_of_goes = Cela retire aussi le bot de { $fonso } sur { $service }.
a_bot_goes = Cela retire aussi un bot sur { $service }.
bot_may_stop = Un bot sur { $service } utilise peut-être cette clé. Si c’est le cas, il continuera de fonctionner, mais pas à son prochain démarrage.
no_new_bots = Les bots de vos Fonsos sur Slack continuent de fonctionner. Pour en connecter de nouveaux, vous devrez à nouveau enregistrer une clé.
bot_then = { $fonso } ne pourra plus y lire de messages ni y répondre. Pour connecter à nouveau un bot, ouvrez « Liens de bots » dans les détails de { $fonso }.
this_bot_uses = { $bot } sur { $service } utilise cette clé.
bot_of_uses = Le bot de { $fonso } sur { $service } utilise cette clé.
a_bot_uses = Un bot sur { $service } utilise cette clé.
off_bot_then = Le bot est désactivé sur votre nouvel ordinateur depuis la restauration, mais votre ancien ordinateur l’utilise peut-être encore. Si vous supprimez la clé, le bot ne fonctionnera pas non plus la prochaine fois qu’il sera lancé sur l’ancien ordinateur.

only_paired = { $computer ->
    [unnamed] Cela ne peut être modifié que depuis un appareil associé à l’ordinateur concerné.
   *[other] Cela ne peut être modifié que depuis un appareil associé à { $computer }.
}
not_verified = Votre identité n’a pas été confirmée. Rien n’a changé.
bad_request = Cela n’a pas fonctionné et rien n’a changé. Alfonso ou CortexKit a peut-être besoin d’une mise à jour.
gone = Cela n’existe plus.
fonso_unknown = { $computer ->
    [unnamed] Ce Fonso n’est pas sur l’ordinateur concerné. Rien n’a changé.
   *[other] Ce Fonso n’est pas sur { $computer }. Rien n’a changé.
}
connected_already = Il est déjà connecté ou en cours de connexion.
new_token_refused = { $service } n’a pas accepté ce jeton. Copiez-le à nouveau et collez-le.
new_tokens_refused = { $service } n’a pas accepté ces jetons. Copiez-les à nouveau et collez-les.
new_token_missing = Le jeton n’est plus dans votre coffre. Collez-le à nouveau.
new_tokens_missing = Les jetons ne sont plus dans votre coffre. Collez-les à nouveau.
press_vault_silent = « { -credential-vault } » ne répond pas pour le moment. Réessayez dans un instant.
press_unreachable = { $service } est injoignable pour le moment. Réessayez dans un instant.
one_fonso_per_app = Sur Slack, chaque Fonso a son propre bot, donc celui-ci ne peut pas être donné à un autre.
no_workspace = Votre espace de travail n’est pas encore connecté. Connectez-le d’abord.
bot_is_off = Ce bot est désactivé. Activez-le d’abord.
person_changed = Le nom a changé depuis que vous l’avez regardé. Regardez à nouveau.
owner_is_for_all = Tous vos Fonsos sur { $service } reconnaissent ce compte comme le vôtre. Si ce n’est pas votre compte, appuyez sur « Pas mon compte… ».
store_damaged = { $computer ->
    [unnamed] « { -chat-bots } » ne peut pas lire ou enregistrer ses données sur l’ordinateur concerné. Rien n’a changé.
   *[other] « { -chat-bots } » ne peut pas lire ou enregistrer ses données sur { $computer }. Rien n’a changé.
}
did_not_work = Cela n’a pas fonctionné. Voici la situation actuelle.

stay_behind = { $computer ->
    [unnamed] { $count ->
        [one] Le bot de { $fonso } sur { $services } ne déménage pas. Après le déménagement, connectez-le à nouveau sur l’autre ordinateur.
       *[other] Les bots de { $fonso } sur { $services } ne déménagent pas. Après le déménagement, connectez-les à nouveau sur l’autre ordinateur.
    }
   *[other] { $count ->
        [one] Le bot de { $fonso } sur { $services } ne déménage pas. Après le déménagement, connectez-le à nouveau sur { $computer }.
       *[other] Les bots de { $fonso } sur { $services } ne déménagent pas. Après le déménagement, connectez-les à nouveau sur { $computer }.
    }
}
