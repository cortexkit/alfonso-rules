certificate_expired = { $services ->
        [missing] Le certificat de ce service a expiré ou n’est pas encore valable.
        [one] { $services } n’est pas joignable, car un certificat a expiré ou n’est pas encore valable.
       *[other] { $services } ne sont pas joignables, car un certificat a expiré ou n’est pas encore valable.
    }
    .help = { $computer ->
        [here] Vérifiez que la date et l’heure de cet ordinateur sont justes.
        [unnamed] Vérifiez que la date et l’heure de l’ordinateur sont justes.
       *[other] Vérifiez que la date et l’heure de { $computer } sont justes.
    }
certificate_untrusted = { $services ->
        [missing] La connexion à ce service a échoué : l’ordinateur ne fait pas confiance à son certificat.
        [one] La connexion à { $services } a échoué : l’ordinateur ne fait pas confiance à un certificat.
       *[other] Les connexions à { $services } ont échoué : l’ordinateur ne fait pas confiance à un certificat.
    }
    .help = { $computer ->
        [here] Si votre réseau ou un antivirus inspecte les connexions, cet ordinateur doit aussi faire confiance à son certificat.
        [unnamed] Si votre réseau ou un antivirus inspecte les connexions, l’ordinateur doit aussi faire confiance à son certificat.
       *[other] Si votre réseau ou un antivirus inspecte les connexions, { $computer } doit aussi faire confiance à son certificat.
    }
certificate_wrong_host = { $services ->
        [missing] Un autre serveur a répondu à la place de ce service.
        [one] { $services } n’est pas joignable, car un autre serveur a répondu.
       *[other] { $services } ne sont pas joignables, car un autre serveur a répondu.
    }
    .help = Vérifiez l’adresse ou demandez à la personne qui gère votre réseau.
proxy_refused = { $services ->
        [missing] Le proxy de votre réseau ne laisse pas passer cette connexion.
       *[other] Le proxy de votre réseau ne laisse pas passer les connexions à { $services }.
    }
    .help = Demandez à la personne qui gère votre réseau de l’autoriser.
proxy_sign_in = { $services ->
        [missing] La connexion a échoué : le proxy de votre réseau demande de s’identifier.
        [one] La connexion à { $services } a échoué : le proxy de votre réseau demande de s’identifier.
       *[other] Les connexions à { $services } ont échoué : le proxy de votre réseau demande de s’identifier.
    }
    .help = Demandez à la personne qui gère votre réseau d’autoriser { -cortexkit } à se connecter sans avoir à s’identifier auprès du proxy.
proxy_unreachable = { $services ->
        [missing] La connexion a échoué : le proxy de votre réseau ne répond pas.
        [one] Le proxy de votre réseau ne répond pas, donc { $services } n’est pas joignable.
       *[other] Le proxy de votre réseau ne répond pas, donc { $services } ne sont pas joignables.
    }
    .help = { $computer ->
        [here] Vérifiez son adresse dans les réglages réseau de cet ordinateur ou demandez à la personne qui gère votre réseau.
        [unnamed] Vérifiez son adresse dans les réglages réseau de l’ordinateur ou demandez à la personne qui gère votre réseau.
       *[other] Vérifiez son adresse dans les réglages réseau de { $computer } ou demandez à la personne qui gère votre réseau.
    }
sign_in_elsewhere = { $services ->
        [missing] Cette session est gardée sur un autre de vos ordinateurs, qui n’est pas joignable en ce moment.
        [one] La session pour { $services } est gardée sur un autre de vos ordinateurs, qui n’est pas joignable en ce moment.
       *[other] Les sessions pour { $services } sont gardées sur un autre de vos ordinateurs, qui n’est pas joignable en ce moment.
    }
    .help = Cela fonctionnera à nouveau quand l’autre ordinateur sera allumé.

asks_each_time = { $tool ->
        [missing] Cet outil peut détruire quelque chose, donc il vous pose la question à chaque fois.
       *[other] { $tool } peut détruire quelque chose, donc cet outil vous pose la question à chaque fois.
    }
busy = « { -service-connections } » a trop à faire en ce moment.
    .help = Réessayez dans un instant.
catching_up = { $computer ->
        [here] Cet ordinateur est encore en train de recevoir les autorisations de vos autres ordinateurs.
        [unnamed] L’ordinateur est encore en train de recevoir les autorisations de vos autres ordinateurs.
       *[other] { $computer } est encore en train de recevoir les autorisations de vos autres ordinateurs.
    }
    .help = Réessayez dans quelques minutes.
changed_meanwhile = Cela a changé entre-temps, donc rien n’a été fait.
    .help = Regardez à nouveau, puis décidez.
check_not_completed = Rien n’a été modifié, car la vérification de votre identité n’a pas abouti.
connection_gone = Cette connexion n’existe plus.
destination_unusable = { $kind ->
        [email] Ce n’est pas une adresse e-mail ou un domaine utilisable ici.
        [web_host] Ce n’est pas l’adresse d’un site web utilisable ici.
       *[other] Cela ne peut pas être utilisé ici.
    }
device_unknown = { $computer ->
        [here] Cet ordinateur ne connaît pas encore votre appareil.
        [unnamed] L’ordinateur ne connaît pas encore votre appareil.
       *[other] { $computer } ne connaît pas encore votre appareil.
    }
    .help = Réessayez dans quelques minutes. Les deux doivent être en ligne.
email_allowed_on_card = L’envoi d’e-mails ne peut pas être autorisé ici.
    .help = Autorisez-le sur la carte d’approbation d’un e-mail ou interdisez-le ici.
fonso_gone = { $fonso ->
        [missing] Ce Fonso n’existe plus.
        [unnamed] Ce Fonso n’existe plus.
       *[other] { $fonso } n’existe plus.
    }
fonsos_unavailable = « { -fonsos-and-projects } » ne répond pas, donc vos Fonsos ne peuvent pas être affichés.
    .help = Réessayez dans un instant.
forbidden_everywhere = { $target ->
        [missing] Vous avez interdit cela sur tous vos ordinateurs.
       *[other] Vous avez interdit { $target } sur tous vos ordinateurs.
    }
    .help = Levez d’abord cette interdiction.
forbidden_here = { $target ->
        [missing] Vous avez interdit cela.
       *[other] Vous avez interdit { $target }.
    }
    .help = Levez d’abord cette interdiction.
keys_not_allowed = « { -service-connections } » n’a pas l’autorisation de voir vos clés dans le coffre.
    .help = Regardez les autorisations de « { -service-connections } ».
key_gone = La clé que vous avez choisie n’existe plus.
    .help = Choisissez-en une autre ou enregistrez-la à nouveau.
keys_unavailable = « { -credential-vault } » ne répond pas, donc vos clés ne peuvent pas être lues.
    .help = Réessayez dans un instant.
local_program_changed = Les réglages de ce programme ont changé depuis que vous les avez regardés.
    .help = Regardez-les à nouveau avant d’autoriser le programme.
limited_to_assigned_mail = Ce Fonso peut lire uniquement les e-mails que vous lui avez attribués.
local_program_gone = Ce programme ne figure plus dans les réglages.
local_programs_failed = { $computer ->
        [here] À cause d’une erreur de { -cortexkit }, les programmes qui proposent des outils sur cet ordinateur ne peuvent pas être affichés.
        [unnamed] À cause d’une erreur de { -cortexkit }, les programmes qui proposent des outils sur l’ordinateur ne peuvent pas être affichés.
       *[other] À cause d’une erreur de { -cortexkit }, les programmes qui proposent des outils sur { $computer } ne peuvent pas être affichés.
    }
    .help = Regardez s’il existe une version plus récente.
local_programs_unavailable = { $computer ->
        [here] { -cortexkit } n’arrive pas à joindre la partie qui lance les programmes qui proposent des outils sur cet ordinateur.
        [unnamed] { -cortexkit } n’arrive pas à joindre la partie qui lance les programmes qui proposent des outils sur l’ordinateur.
       *[other] { -cortexkit } n’arrive pas à joindre la partie qui lance les programmes qui proposent des outils sur { $computer }.
    }
    .help = Réessayez dans un instant.
only_on_this_computer = { $computer ->
        [here] Cela ne fonctionne que dans l’application Alfonso de cet ordinateur.
        [unnamed] Cela ne fonctionne que dans l’application Alfonso de l’ordinateur.
       *[other] Cela ne fonctionne que dans l’application Alfonso de { $computer }.
    }
permission_outdated = Ce que vous avez confirmé n’est plus à jour, donc rien n’a été autorisé.
    .help = Ouvrez-le à nouveau et confirmez-le encore une fois.
plugin_gone = { $plugin ->
        [missing] Cette extension n’est plus installée.
       *[other] L’extension { $plugin } n’est plus installée.
    }
public_mail_domain = Tout le monde peut avoir une adresse chez { $domain }, donc ce domaine ne peut pas être autorisé en entier.
    .help = Autorisez plutôt des adresses précises.
server_already_added = Vous avez déjà ajouté ce serveur.
server_name_taken = Un autre serveur que vous avez ajouté porte déjà ce nom.
    .help = Choisissez un autre nom.
shared_permissions_wait = Les autorisations que vous avez accordées pour plusieurs ordinateurs ne s’appliquent pas pour le moment sur cet ordinateur, car « { -connected-devices } » n’a pas répondu depuis le dernier démarrage.
shared_permissions_full = Il n’y a plus de place pour une autre autorisation valable sur tous vos ordinateurs.
    .help = Révoquez celles dont vous n’avez plus besoin.
too_many_rules = Ce service a trop de règles pour qu’elles soient toutes affichées.
    .help = Retirez celles dont vous n’avez plus besoin.
tool_changed = Le service a modifié { $tool } entre-temps.
    .help = Regardez à nouveau cet outil avant de l’autoriser.
tool_gone = Le service ne propose plus { $tool }.
tool_off = { $tool ->
        [missing] Cet outil est désactivé, donc il n’y a rien à autoriser.
       *[other] L’outil { $tool } est désactivé, donc il n’y a rien à autoriser.
    }
    .help = Activez-le d’abord.
tool_returns_secrets = L’outil { $tool } donne des mots de passe ou des clés, donc il ne peut pas être autorisé.

plugin_conflicts = { $other ->
        [missing] { $name ->
                [missing] Un nom que cette extension utilise est déjà pris.
               *[other] Cette extension utilise le nom { $name }, qui est déjà pris.
            }
       *[other] { $name ->
                [missing] { $other } utilise déjà le même nom pour un outil.
               *[other] { $other } utilise déjà le nom { $name }.
            }
    }
    .help = { $other ->
        [missing] Seul l’éditeur de l’extension peut changer ce nom.
       *[other] Retirez d’abord { $other }.
    }
plugin_damaged = Les fichiers de cette extension ne sont pas ceux que son éditeur a signés, donc elle n’est pas installée.
    .help = Réessayez plus tard.
plugin_invalid = Cette extension a un défaut que seul son éditeur peut corriger.
plugin_review_slow = La vérification de cette extension a pris trop de temps.
    .help = Réessayez.
plugin_unreadable = Les fichiers de cette extension n’ont pas pu être lus.
    .help = Réessayez dans un instant.
sign_in_only_cortexkit = Pour l’instant, seules les extensions de { -cortexkit } peuvent utiliser ce type de session.
too_many_fonsos = Vous avez trop de Fonsos pour qu’une seule question les affiche tous.
    .help = Mettez à la retraite les Fonsos dont vous n’avez plus besoin.
too_many_plugins = Il y a trop d’extensions à la fois.
    .help = Choisissez-en moins.

answer_not_passed_on = { $computer ->
        [here] Vos autres ordinateurs ne voient pas quelles autorisations s’appliquent sur cet ordinateur, car « { -connected-devices } » n’a pas transmis cette information depuis plus d’une heure.
        [unnamed] Vos autres ordinateurs ne voient pas quelles autorisations s’appliquent sur l’ordinateur, car « { -connected-devices } » n’a pas transmis cette information depuis plus d’une heure.
       *[other] Vos autres ordinateurs ne voient pas quelles autorisations s’appliquent sur { $computer }, car « { -connected-devices } » n’a pas transmis cette information depuis plus d’une heure.
    }
    .help = Vérifiez que « { -connected-devices } » est bien lancé.
bot_app_inactive = Le bot GitHub { $bot } ne peut pas encore être utilisé, car sa session n’est pas active.
    .help = Si son application a été supprimée sur GitHub, donnez un nouveau bot au Fonso.
bot_has_several_apps = { $fonso ->
        [unnamed] Le bot GitHub { $bot } ne peut pas encore être utilisé : son Fonso a plusieurs nouveaux bots, mais un Fonso ne peut en avoir qu’un.
       *[other] Le bot GitHub { $bot } ne peut pas encore être utilisé : { $fonso } a plusieurs nouveaux bots, mais un Fonso ne peut en avoir qu’un.
    }
    .help = Supprimez ceux dont vous ne voulez pas.
bot_has_several_owners = { $fonso ->
        [unnamed] Le bot GitHub d’un Fonso a des autorisations pour les dépôts de plusieurs propriétaires ({ $owners }), donc rien ne change pour lui.
       *[other] Le bot GitHub de { $fonso } a des autorisations pour les dépôts de plusieurs propriétaires ({ $owners }), donc rien ne change pour lui.
    }
    .help = Révoquez celles qui ne sont plus justes. D’ici là, le bot garde les autorisations qu’il a.
bot_home_unknown = { $computer ->
        [here] Au moins un bot GitHub ne peut pas écrire depuis cet ordinateur, car { -cortexkit } ne sait pas sur quel ordinateur se trouve son Fonso. Durée : { $for }.
        [unnamed] Au moins un bot GitHub ne peut pas écrire depuis l’ordinateur, car { -cortexkit } ne sait pas sur quel ordinateur se trouve son Fonso. Durée : { $for }.
       *[other] Au moins un bot GitHub ne peut pas écrire depuis { $computer }, car { -cortexkit } ne sait pas sur quel ordinateur se trouve son Fonso. Durée : { $for }.
    }
    .help = Cela se règle en général tout seul. Sinon, redémarrez { -cortexkit }.
bot_identity_taken = { $computer ->
        [here] Le bot GitHub { $bot } ne peut pas être utilisé, car cet ordinateur a déjà un bot avec la même identité.
        [unnamed] Le bot GitHub { $bot } ne peut pas être utilisé, car l’ordinateur a déjà un bot avec la même identité.
       *[other] Le bot GitHub { $bot } ne peut pas être utilisé, car { $computer } a déjà un bot avec la même identité.
    }
    .help = Supprimez celui dont vous ne voulez pas.
bot_is_second = { $fonso ->
        [unnamed] Le bot GitHub { $bot } ne peut pas être utilisé : son Fonso a déjà { $other }, et un Fonso ne peut en avoir qu’un.
       *[other] Le bot GitHub { $bot } ne peut pas être utilisé : { $fonso } a déjà { $other }, et un Fonso ne peut en avoir qu’un.
    }
    .help = Supprimez celui dont vous ne voulez pas.
bot_permissions_waiting = { $computer ->
        [here] Les nouvelles autorisations pour les bots GitHub ne s’appliquent pas encore sur cet ordinateur.
        [unnamed] Les nouvelles autorisations pour les bots GitHub ne s’appliquent pas encore sur l’ordinateur.
       *[other] Les nouvelles autorisations pour les bots GitHub ne s’appliquent pas encore sur { $computer }.
    }
    .help = Si cela continue, laissez { -cortexkit } se vérifier lui-même. Ce que vous avez autorisé auparavant s’applique toujours.
bus_unreachable = « { -service-connections } » n’arrive plus à joindre « { -message-bus } » depuis { $for }. Vos Fonsos recevront leurs avis plus tard.
    .help = Si cela continue, laissez { -cortexkit } se vérifier lui-même.
denial_not_passed_on = Quelque chose que vous avez interdit ne l’est peut-être pas encore sur vos autres ordinateurs, car « { -connected-devices } » n’a pas transmis cette interdiction.
    .help = Vérifiez que « { -connected-devices } » fonctionne. En attendant que l’interdiction soit transmise, appliquez-la directement sur les autres ordinateurs.
fault_recovered = « { -service-connections } » a eu une erreur et l’a corrigée sans aide.
github_app_sign_in = Les avis de GitHub n’arrivent pas, car l’application GitHub de { -cortexkit } n’est plus connectée.
    .help = Connectez GitHub à nouveau.
github_key_sign_in = { $repositories ->
        [missing] GitHub n’accepte plus la clé enregistrée, donc les Fonsos ne peuvent pas lire le journal d’une compilation échouée.
       *[other] GitHub n’accepte plus la clé enregistrée, donc plus aucun avis n’arrive de { $repositories }.
    }
    .help = Enregistrez une nouvelle clé.
hub_unreachable = { $computer ->
        [here] Les avis de GitHub n’arrivent plus jusqu’à cet ordinateur depuis { $for }. Ils arriveront plus tard.
        [unnamed] Les avis de GitHub n’arrivent plus jusqu’à l’ordinateur depuis { $for }. Ils arriveront plus tard.
       *[other] Les avis de GitHub n’arrivent plus jusqu’à { $computer } depuis { $for }. Ils arriveront plus tard.
    }
    .help = Si cela continue, laissez { -cortexkit } se vérifier lui-même.
newer_version_for_denial = { $computer ->
        [here] Quelque chose que vous avez interdit sur un autre ordinateur ne peut pas être lu sur celui-ci, donc l’interdiction ne s’applique pas ici.
        [unnamed] Quelque chose que vous avez interdit ne peut pas être lu sur un ordinateur, donc l’interdiction ne s’y applique pas.
       *[other] Quelque chose que vous avez interdit sur un autre ordinateur ne peut pas être lu sur { $computer }, donc l’interdiction ne s’y applique pas.
    }
    .help = Mettez « { -service-connections } » à jour.
newer_version_for_device = { $computer ->
        [here] L’un de vos appareils ou ordinateurs ne peut pas être vérifié sur cet ordinateur.
        [unnamed] L’un de vos appareils ou ordinateurs ne peut pas être vérifié sur l’ordinateur.
       *[other] L’un de vos appareils ou ordinateurs ne peut pas être vérifié sur { $computer }.
    }
    .help = { $computer ->
        [here] Mettez « { -service-connections } » à jour. D’ici là, les nouvelles autorisations que vous confirmez avec l’appareil concerné ne s’appliquent pas ici. Les précédentes s’appliquent toujours.
        [unnamed] Mettez « { -service-connections } » à jour. D’ici là, les nouvelles autorisations que vous confirmez avec l’appareil concerné ne s’y appliquent pas. Les précédentes s’appliquent toujours.
       *[other] Mettez « { -service-connections } » à jour. D’ici là, les nouvelles autorisations que vous confirmez avec l’appareil concerné ne s’y appliquent pas. Les précédentes s’appliquent toujours.
    }
not_watching = Aucun de vos ordinateurs ne surveille GitHub, donc aucun avis n’en arrive.
    .help = Si cela dure plus d’une minute, choisissez l’ordinateur qui doit surveiller GitHub et exécutez la commande sur cet ordinateur-là.
notices_failing = Les avis ne peuvent pas être transmis à vos Fonsos en ce moment. Un nouvel essai se fera automatiquement.
notices_skipped = { $count ->
        [0] Des avis n’ont pas pu être transmis et ont été ignorés.
        [one] Un avis n’a pas pu être transmis et a été ignoré.
        [many] { $count } d’avis n’ont pas pu être transmis et ont été ignorés.
       *[other] { $count } avis n’ont pas pu être transmis et ont été ignorés.
    }
notices_stopped = Les avis ne sont plus transmis à vos Fonsos.
    .help = Redémarrez « { -service-connections } ».
reading_fails = { $subject ->
        [builds] Les compilations de { $repositories } ne peuvent pas être lues sur GitHub, donc aucun avis n’arrive à leur sujet.
        [issues] Les issues de { $repositories } ne peuvent pas être lues sur GitHub, donc aucun avis n’arrive à leur sujet.
        [pull_requests] Les pull requests de { $repositories } ne peuvent pas être lues sur GitHub, donc aucun avis n’arrive à leur sujet.
        [releases] Les versions publiées de { $repositories } ne peuvent pas être lues sur GitHub, donc aucun avis n’arrive à leur sujet.
       *[other] Quelque chose de { $repositories } ne peut pas être lu sur GitHub, donc aucun avis n’arrive à ce sujet.
    }
    .help = Un nouvel essai se fait toutes les heures. Si cela continue, la clé enregistrée n’a peut-être pas toutes les autorisations nécessaires sur GitHub.
relay_not_for_account = Votre compte ne reçoit pas d’avis de GitHub via { -cortexkit }.
    .help = Connectez GitHub à nouveau.
relay_replaced = Un autre de vos ordinateurs s’occupe maintenant des avis de GitHub.
relay_sign_in = { -cortexkit } n’accepte plus la session pour les avis de GitHub.
    .help = Connectez GitHub à nouveau.
relay_silent = En ce moment, les avis de GitHub n’arrivent pas tout de suite. À la place, ils sont consultés à quelques minutes d’intervalle.
relay_unreachable = Aucun avis de GitHub ne peut arriver en ce moment.
    .help = Un nouvel essai se fera automatiquement. Les avis attendent jusqu’à 7 jours. Ensuite, ils sont perdus.
removal_not_passed_on = Une autorisation que vous avez révoquée s’applique peut-être encore sur vos autres ordinateurs, car « { -connected-devices } » n’a pas transmis cette révocation depuis plus d’une heure.
    .help = Vérifiez que « { -connected-devices } » fonctionne. En attendant que la révocation soit transmise, révoquez l’autorisation directement sur les autres ordinateurs.
repositories_unknown = { $repositories ->
        [one] Le dépôt { $repositories } ne peut pas être surveillé, car la connexion « GitHub Actions » a été retirée.
       *[other] Les dépôts { $repositories } ne peuvent pas être surveillés, car la connexion « GitHub Actions » a été retirée.
    }
    .help = Retirez la clé GitHub enregistrée, puis enregistrez-la à nouveau.
repositories_unreadable = La clé GitHub enregistrée ne peut pas lire { $repositories }, donc aucun avis n’en arrive.
    .help = Donnez accès à la clé sur GitHub ou enregistrez-en une autre.
service_changed_tools = { $affects ->
        [notices] { $service } a modifié quelque chose dont « { -service-connections } » a besoin, donc certains de ses avis n’arrivent pas.
        [code_search] { $service } a modifié quelque chose dont « { -service-connections } » a besoin, donc la recherche dans le code public ne fonctionne pas.
       *[other] { $service } a modifié quelque chose dont « { -service-connections } » a besoin, donc la recherche web avec ce service ne fonctionne pas.
    }
    .help = Mettez « { -service-connections } » à jour.
service_lost_tools = { $affects ->
        [notices] En ce moment, { $service } ne propose pas quelque chose dont « { -service-connections } » a besoin, donc certains de ses avis n’arrivent pas.
        [code_search] En ce moment, { $service } ne propose pas quelque chose dont « { -service-connections } » a besoin, donc la recherche dans le code public ne fonctionne pas.
       *[other] En ce moment, { $service } ne propose pas quelque chose dont « { -service-connections } » a besoin, donc la recherche web avec ce service ne fonctionne pas.
    }
sign_in_broken = { $services ->
        [one] La session ou la clé pour { $services } ne fonctionne plus.
       *[other] Les sessions ou les clés pour { $services } ne fonctionnent plus.
    }
    .help = Reconnectez-vous ou enregistrez à nouveau la clé.
starting = « { -service-connections } » démarre.
vault_too_old = Les bots GitHub ne fonctionnent pas, car la version de « { -credential-vault } » est trop ancienne pour cette version de « { -service-connections } ».
    .help = Mettez « { -credential-vault } » à jour.
watched_elsewhere = { $watcher ->
        [missing] Un autre de vos ordinateurs surveille GitHub.
        [unnamed] Un autre de vos ordinateurs surveille GitHub.
       *[other] { $watcher } surveille GitHub pour tous vos ordinateurs.
    }
watching_not_allowed = GitHub n’est pas encore surveillé, car « { -fonsos-and-projects } » ne l’a pas autorisé.
    .help = Cela prend en général moins d’une minute.
watching_stalled = GitHub et d’autres services n’ont pas été consultés depuis { $for }.
    .help = Si cela continue, laissez { -cortexkit } se vérifier lui-même.
watching_stopped = GitHub et d’autres services ne sont plus surveillés.
    .help = Redémarrez « { -service-connections } ».
watching_through_app = { $watched ->
        [missing] GitHub est surveillé par l’application de { -cortexkit }.
       *[other] { $repositories ->
                [missing] GitHub est surveillé par l’application de { -cortexkit }.
               *[other] Dépôts surveillés par l’application GitHub de { -cortexkit } : { $watched } sur { $repositories }.
            }
    }

add_local_servers = { $servers ->
        [one] { $computer ->
                [here] { $servers } fonctionnait sur votre ancien ordinateur, mais ne peut pas encore démarrer sur cet ordinateur.
                [unnamed] { $servers } fonctionnait sur votre ancien ordinateur, mais ne peut pas encore démarrer sur l’ordinateur.
               *[other] { $servers } fonctionnait sur votre ancien ordinateur, mais ne peut pas encore démarrer sur { $computer }.
            }
       *[other] { $computer ->
                [here] { $servers } fonctionnaient sur votre ancien ordinateur, mais ne peuvent pas encore démarrer sur cet ordinateur.
                [unnamed] { $servers } fonctionnaient sur votre ancien ordinateur, mais ne peuvent pas encore démarrer sur l’ordinateur.
               *[other] { $servers } fonctionnaient sur votre ancien ordinateur, mais ne peuvent pas encore démarrer sur { $computer }.
            }
    }
    .help = { $servers ->
        [one] Ajoutez-le à nouveau sous le même nom, comme serveur MCP.
       *[other] Ajoutez-les à nouveau sous les mêmes noms, comme serveurs MCP.
    }

catalog_unreadable = « { -service-connections } » ne peut pas démarrer, car les fichiers contenant ses services ne peuvent pas être lus.
    .help = Laissez { -cortexkit } remettre ces fichiers en place.
list_damaged = « { -service-connections } » ne peut pas démarrer, car sa liste des autorisations révoquées est endommagée ({ $files }).
    .help = { $files ->
        [one] Sortez le fichier endommagé de { $folder }, puis redémarrez « { -service-connections } ». Si vous avez restauré une base de données plus ancienne, vérifiez vos autorisations juste après : certaines que vous aviez révoquées s’appliquent peut-être à nouveau.
       *[other] Sortez les fichiers endommagés de { $folder }, puis redémarrez « { -service-connections } ». Si vous avez restauré une base de données plus ancienne, vérifiez vos autorisations juste après : certaines que vous aviez révoquées s’appliquent peut-être à nouveau.
    }

damaged_backup = Un fichier de cette sauvegarde est endommagé, donc « { -service-connections } » n’a rien restauré.
    .help = Rien n’a changé ici. Choisissez une autre sauvegarde.
tool_on_plugin = { $tool } dans { $plugin }
allow_tool_once = Autoriser { $tool } à s’exécuter une fois dans { $plugin } avec les informations affichées ?
allow_tool_once_cut = Autoriser { $tool } à s’exécuter une fois dans { $plugin } ? Ce qui sera envoyé n’est pas entièrement affiché ici, car c’est trop long.
secret_is_hidden = Quelque chose qui ressemble à un mot de passe ou à une clé sera aussi envoyé, même si c’est masqué ici.
reads_only = L’outil ne fait que lire des données dans { $plugin } et ne modifie rien.
changes_data = L’outil modifie des données dans { $plugin }.
can_delete_data = L’outil peut supprimer ou écraser des données dans { $plugin }. Cela ne peut pas toujours être annulé.
may_change_data = { $plugin } n’indique pas si l’outil modifie des données.
service_asks_too = { $plugin } vous demande une confirmation avant de répondre.
action = Action
use_plugin_for = Utiliser « { $plugin } » pour { $tool }
effect = Effet
effect_reads = Ne fait que lire
effect_changes = Modifie des données
effect_deletes = Peut supprimer des données
effect_unknown = Inconnu
allow_once = Autoriser une fois
do_not_allow = Ne pas autoriser
always_allow_this = { $where ->
        [missing] Toujours autoriser { $fonso } à utiliser cet outil
       *[this_computer] Toujours autoriser { $fonso } à utiliser cet outil sur cet ordinateur
    }
always_allow_this_fonso = { $where ->
        [missing] Toujours autoriser ce Fonso à utiliser cet outil
       *[this_computer] Toujours autoriser ce Fonso à utiliser cet outil sur cet ordinateur
    }
always_allow_this_fonsos_emails = { $where ->
        [missing] Toujours autoriser ce Fonso à envoyer des e-mails à { $address }
       *[this_computer] Toujours autoriser ce Fonso à envoyer des e-mails à { $address } sur cet ordinateur
    }
will_send = Sera envoyé
what_it_sends = Ce qui est envoyé
tool_in_plugin = { $tool } dans { $plugin }
preview_is_cut = Tout n’est pas affiché ici, seulement les premiers { $shown } sur { $total }. Tout est envoyé.
unseen_characters = Les caractères invisibles sont affichés sous forme de codes, par exemple \u202e.
sends_nothing = (rien n’est envoyé)

send_email_with = Envoyer un e-mail avec { $plugin }
send_this_email_with = Envoyer cet e-mail avec { $plugin } ?
send = Envoyer
do_not_send = Ne pas envoyer
always_allow_emails = { $where ->
        [missing] Toujours autoriser { $fonso } à envoyer des e-mails à { $address }
       *[this_computer] Toujours autoriser { $fonso } à envoyer des e-mails à { $address } sur cet ordinateur
    }
signature = Signature
none_added = Aucune ajoutée
email = E-mail

needs_more_access = { $plugin } a besoin d’un accès plus large
needs_permission_at = { $plugin } a besoin d’une autorisation sur { $service }
needs_another_permission = { $plugin } a besoin d’une autre autorisation
wants_to_use_tool = { $fonso } veut utiliser « { $tool } » dans { $plugin }.
a_fonso_wants_tool = Un Fonso veut utiliser « { $tool } » dans { $plugin }.
a_fonso_wants_plugin = Un Fonso veut utiliser { $plugin }.
sign_in_lacks_it = La session ne le permet pas encore.
your_sign_in_lacks_it = Votre session pour { $service } ne le permet pas encore.
signed_in_without = Vous avez ouvert une session sur { $service }, mais il y manque encore la coche pour : { $missing }.
signed_in_without_permissions = { $how ->
        [tick] Vous avez ouvert une session sur { $service }, mais il y manque encore la coche pour : { WORDS($permissions, -plexus-permission) }.
       *[allow] Vous avez ouvert une session sur { $service }, mais cela n’y est pas encore autorisé : { WORDS($permissions, -plexus-permission) }.
    }
you_decide_there = C’est vous qui décidez, sur la page de { $service }. Une autorisation n’est ajoutée que là-bas.
missing = Ce qui manque
missing_permissions = { WORDS($permissions, -plexus-permission) }
and_more = et { $count ->
        [one] { $count } autre
        [many] { $count } d’autres
       *[other] { $count } autres
    }
counts_for = Valable pour
every_fonso_with = Tous les Fonsos qui peuvent utiliser { $plugin }
on_that_page = Sur cette page-là
tick_each_box = Cochez la case de chaque autorisation ; { $service } ne le fera peut-être pas pour vous
choose_allow = Confirmez-le là-bas
tick_the_missing = { $count ->
        [1] Cochez l’autorisation qui manque ; { $service } ne le fera peut-être pas pour vous
        [many] Cochez les { $count } d’autorisations qui manquent ; { $service } ne le fera peut-être pas pour vous
       *[other] Cochez les { $count } autorisations qui manquent ; { $service } ne le fera peut-être pas pour vous
    }
tick_again = Cochez « { $missing } », et cochez à nouveau ce que vous aviez déjà autorisé. La page ne s’en souvient peut-être pas.
tick_all_again = Cochez ce qui manque, et cochez à nouveau ce que vous aviez déjà autorisé. La page ne s’en souvient peut-être pas.
also_waiting = Aussi en attente
waiting_fonsos = { $fonsos }
waiting_count = { $count ->
        [one] { $count } Fonso
        [many] { $count } de Fonsos
       *[other] { $count } Fonsos
    }
add_permission = Ajouter une autorisation…
add_access = Ajouter un accès…
not_now = Pas maintenant
do_not_ask_again = Ne plus demander
after_do_not_ask = « Ne plus demander » vaut pour tous les Fonsos. Les outils qui en ont besoin disparaissent alors de leurs listes jusqu’à ce que vous réactiviez les demandes sur la page de l’extension.

calls_service = Se connecte à { $host }
sign_in_with = { $how ->
       *[oauth] Vous vous connectez sur la page du service
        [api_key] Nécessite une clé d’API à vous
        [none] Aucune connexion nécessaire
    }
server_tools_ask_first = Ses outils sont affichés une fois la connexion établie. Chacun vous demande d’abord, sauf si le service indique qu’il ne fait que lire.
server_tools_with_exceptions = Ses outils sont affichés une fois la connexion établie. Ceux qui modifient des données vous demandent d’abord. Si le service indique qu’ils ne suppriment et n’écrasent rien, ceux-ci ne demandent pas : { $tools }.
sign_in_access = Autorisations de la session : { WORDS($permissions, -plexus-permission) }
sign_in_access_names = Autorisations de la session : { $names }
already_installed = L’extension { $plugin } est déjà installée et ne change pas.
no_service_connection = N’ajoute aucune connexion à un service.
skill_has_scripts = La compétence « { $skill } » contient des fichiers de script. Ils ne s’exécutent pas tout seuls, mais un Fonso peut les exécuter.
skills_have_scripts = Ces compétences contiennent des fichiers de script : { $skills }. Ils ne s’exécutent pas tout seuls, mais un Fonso peut les exécuter.
which_fonsos_may_use = Quels Fonsos peuvent utiliser { $plugins } ?
which_fonsos_after_update = Quels Fonsos peuvent utiliser { $plugins } après cette mise à jour ? Ceux que vous ne choisissez pas perdent l’accès.
more_fonsos_may_use = Donner accès à { $plugin } à d’autres Fonsos ?
keep_their_access = Les Fonsos qui y ont déjà accès le gardent.

# --- Rows on the page of the permissions

row_can_use_plugin = Peut utiliser { $plugin }.
row_tool = { $plugin } : { $tool }
row_all_tools = { $plugin } : Tous les outils
row_may_use_tool = { $who } peut, sans vous demander, utiliser « { $tool } » dans { $plugin }
row_may_use_tool_for = { $place ->
        [subdomains] { $who } peut, sans vous demander, utiliser « { $tool } » dans { $plugin } à destination de { $address } ou de l’un de ses sous-domaines
        [everyone_at] { $who } peut, sans vous demander, utiliser « { $tool } » dans { $plugin } à destination de n’importe quelle adresse e-mail de { $address }
       *[exact] { $who } peut, sans vous demander, utiliser « { $tool } » dans { $plugin } à destination de { $address }
    }
row_may_use_all = { $who } peut, sans vous demander, utiliser tous les outils dans { $plugin }
row_may_use_all_for = { $place ->
        [subdomains] { $who } peut, sans vous demander, utiliser tous les outils dans { $plugin } à destination de { $address } ou de l’un de ses sous-domaines
        [everyone_at] { $who } peut, sans vous demander, utiliser tous les outils dans { $plugin } à destination de n’importe quelle adresse e-mail de { $address }
       *[exact] { $who } peut, sans vous demander, utiliser tous les outils dans { $plugin } à destination de { $address }
    }
row_may_do = { $address ->
        [missing] { $who } peut, sans vous demander, faire ceci : « { $what } »
       *[other] { $place ->
                [missing] { $who } peut, sans vous demander, faire ceci : « { $what } »
                [subdomains] { $who } peut, sans vous demander, faire ceci à destination de { $address } et de tous ses sous-domaines : « { $what } »
                [everyone_at] { $who } peut, sans vous demander, faire ceci à destination de n’importe quelle adresse e-mail de { $address } : « { $what } »
               *[exact] { $who } peut, sans vous demander, faire ceci à destination de { $address } : « { $what } »
            }
    }
row_may_not_use_tool = { $who } ne peut pas utiliser « { $tool } » dans { $plugin }
row_may_not_use_tool_for = { $place ->
        [subdomains] { $who } ne peut pas utiliser « { $tool } » dans { $plugin } à destination de { $address } ni de ses sous-domaines
        [everyone_at] { $who } ne peut pas utiliser « { $tool } » dans { $plugin } à destination d’une adresse e-mail de { $address }, quelle qu’elle soit
       *[exact] { $who } ne peut pas utiliser « { $tool } » dans { $plugin } à destination de { $address }
    }
row_may_not_use_all = { $who } ne peut utiliser aucun outil dans { $plugin }
row_may_not_use_all_for = { $place ->
        [subdomains] { $who } ne peut utiliser aucun outil dans { $plugin } à destination de { $address } ni de ses sous-domaines
        [everyone_at] { $who } ne peut utiliser aucun outil dans { $plugin } à destination d’une adresse e-mail de { $address }, quelle qu’elle soit
       *[exact] { $who } ne peut utiliser aucun outil dans { $plugin } à destination de { $address }
    }
row_may_not_do = { $address ->
        [missing] { $who } ne peut pas faire ceci : « { $what } »
       *[other] { $place ->
                [missing] { $who } ne peut pas faire ceci : « { $what } »
                [subdomains] { $who } ne peut pas faire ceci à destination de { $address } ni de ses sous-domaines : « { $what } »
                [everyone_at] { $who } ne peut pas faire ceci à destination d’une adresse e-mail de { $address }, quelle qu’elle soit : « { $what } »
               *[exact] { $who } ne peut pas faire ceci à destination de { $address } : « { $what } »
            }
    }
row_may_use_tool_any = Tous les Fonsos peuvent, sans vous demander, utiliser « { $tool } » dans { $plugin }
row_may_use_tool_for_any = { $place ->
        [subdomains] Tous les Fonsos peuvent, sans vous demander, utiliser « { $tool } » dans { $plugin } à destination de { $address } ou de l’un de ses sous-domaines
        [everyone_at] Tous les Fonsos peuvent, sans vous demander, utiliser « { $tool } » dans { $plugin } à destination de n’importe quelle adresse e-mail de { $address }
       *[exact] Tous les Fonsos peuvent, sans vous demander, utiliser « { $tool } » dans { $plugin } à destination de { $address }
    }
row_may_use_all_any = Tous les Fonsos peuvent, sans vous demander, utiliser tous les outils dans { $plugin }
row_may_use_all_for_any = { $place ->
        [subdomains] Tous les Fonsos peuvent, sans vous demander, utiliser tous les outils dans { $plugin } à destination de { $address } ou de l’un de ses sous-domaines
        [everyone_at] Tous les Fonsos peuvent, sans vous demander, utiliser tous les outils dans { $plugin } à destination de n’importe quelle adresse e-mail de { $address }
       *[exact] Tous les Fonsos peuvent, sans vous demander, utiliser tous les outils dans { $plugin } à destination de { $address }
    }
row_may_do_any = { $address ->
        [missing] Tous les Fonsos peuvent, sans vous demander, faire ceci : « { $what } »
       *[other] { $place ->
                [missing] Tous les Fonsos peuvent, sans vous demander, faire ceci : « { $what } »
                [subdomains] Tous les Fonsos peuvent, sans vous demander, faire ceci à destination de { $address } et de tous ses sous-domaines : « { $what } »
                [everyone_at] Tous les Fonsos peuvent, sans vous demander, faire ceci à destination de n’importe quelle adresse e-mail de { $address } : « { $what } »
               *[exact] Tous les Fonsos peuvent, sans vous demander, faire ceci à destination de { $address } : « { $what } »
            }
    }
row_may_not_use_tool_any = Aucun Fonso ne peut utiliser « { $tool } » dans { $plugin }
row_may_not_use_tool_for_any = { $place ->
        [subdomains] Aucun Fonso ne peut utiliser « { $tool } » dans { $plugin } à destination de { $address } ni de ses sous-domaines
        [everyone_at] Aucun Fonso ne peut utiliser « { $tool } » dans { $plugin } à destination d’une adresse e-mail de { $address }, quelle qu’elle soit
       *[exact] Aucun Fonso ne peut utiliser « { $tool } » dans { $plugin } à destination de { $address }
    }
row_may_not_use_all_any = Aucun Fonso ne peut utiliser le moindre outil dans { $plugin }
row_may_not_use_all_for_any = { $place ->
        [subdomains] Aucun Fonso ne peut utiliser le moindre outil dans { $plugin } à destination de { $address } ni de ses sous-domaines
        [everyone_at] Aucun Fonso ne peut utiliser le moindre outil dans { $plugin } à destination d’une adresse e-mail de { $address }, quelle qu’elle soit
       *[exact] Aucun Fonso ne peut utiliser le moindre outil dans { $plugin } à destination de { $address }
    }
row_may_not_do_any = { $address ->
        [missing] Aucun Fonso ne peut faire ceci : « { $what } »
       *[other] { $place ->
                [missing] Aucun Fonso ne peut faire ceci : « { $what } »
                [subdomains] Aucun Fonso ne peut faire ceci à destination de { $address } ni de ses sous-domaines : « { $what } »
                [everyone_at] Aucun Fonso ne peut faire ceci à destination d’une adresse e-mail de { $address }, quelle qu’elle soit : « { $what } »
               *[exact] Aucun Fonso ne peut faire ceci à destination de { $address } : « { $what } »
            }
    }
row_may_use_tool_no_fonso = Les appels d’outil sans Fonso peuvent, sans vous demander, utiliser « { $tool } » dans { $plugin }
row_may_use_tool_for_no_fonso = { $place ->
        [subdomains] Les appels d’outil sans Fonso peuvent, sans vous demander, utiliser « { $tool } » dans { $plugin } à destination de { $address } ou de l’un de ses sous-domaines
        [everyone_at] Les appels d’outil sans Fonso peuvent, sans vous demander, utiliser « { $tool } » dans { $plugin } à destination de n’importe quelle adresse e-mail de { $address }
       *[exact] Les appels d’outil sans Fonso peuvent, sans vous demander, utiliser « { $tool } » dans { $plugin } à destination de { $address }
    }
row_may_use_all_no_fonso = Les appels d’outil sans Fonso peuvent, sans vous demander, utiliser tous les outils dans { $plugin }
row_may_use_all_for_no_fonso = { $place ->
        [subdomains] Les appels d’outil sans Fonso peuvent, sans vous demander, utiliser tous les outils dans { $plugin } à destination de { $address } ou de l’un de ses sous-domaines
        [everyone_at] Les appels d’outil sans Fonso peuvent, sans vous demander, utiliser tous les outils dans { $plugin } à destination de n’importe quelle adresse e-mail de { $address }
       *[exact] Les appels d’outil sans Fonso peuvent, sans vous demander, utiliser tous les outils dans { $plugin } à destination de { $address }
    }
row_may_do_no_fonso = { $address ->
        [missing] Les appels d’outil sans Fonso peuvent, sans vous demander, faire ceci : « { $what } »
       *[other] { $place ->
                [missing] Les appels d’outil sans Fonso peuvent, sans vous demander, faire ceci : « { $what } »
                [subdomains] Les appels d’outil sans Fonso peuvent, sans vous demander, faire ceci à destination de { $address } et de tous ses sous-domaines : « { $what } »
                [everyone_at] Les appels d’outil sans Fonso peuvent, sans vous demander, faire ceci à destination de n’importe quelle adresse e-mail de { $address } : « { $what } »
               *[exact] Les appels d’outil sans Fonso peuvent, sans vous demander, faire ceci à destination de { $address } : « { $what } »
            }
    }
row_may_not_use_tool_no_fonso = Les appels d’outil sans Fonso ne peuvent pas utiliser « { $tool } » dans { $plugin }
row_may_not_use_tool_for_no_fonso = { $place ->
        [subdomains] Les appels d’outil sans Fonso ne peuvent pas utiliser « { $tool } » dans { $plugin } à destination de { $address } ni de ses sous-domaines
        [everyone_at] Les appels d’outil sans Fonso ne peuvent pas utiliser « { $tool } » dans { $plugin } à destination d’une adresse e-mail de { $address }, quelle qu’elle soit
       *[exact] Les appels d’outil sans Fonso ne peuvent pas utiliser « { $tool } » dans { $plugin } à destination de { $address }
    }
row_may_not_use_all_no_fonso = Les appels d’outil sans Fonso ne peuvent utiliser aucun outil dans { $plugin }
row_may_not_use_all_for_no_fonso = { $place ->
        [subdomains] Les appels d’outil sans Fonso ne peuvent utiliser aucun outil dans { $plugin } à destination de { $address } ni de ses sous-domaines
        [everyone_at] Les appels d’outil sans Fonso ne peuvent utiliser aucun outil dans { $plugin } à destination d’une adresse e-mail de { $address }, quelle qu’elle soit
       *[exact] Les appels d’outil sans Fonso ne peuvent utiliser aucun outil dans { $plugin } à destination de { $address }
    }
row_may_not_do_no_fonso = { $address ->
        [missing] Les appels d’outil sans Fonso ne peuvent pas faire ceci : « { $what } »
       *[other] { $place ->
                [missing] Les appels d’outil sans Fonso ne peuvent pas faire ceci : « { $what } »
                [subdomains] Les appels d’outil sans Fonso ne peuvent pas faire ceci à destination de { $address } ni de ses sous-domaines : « { $what } »
                [everyone_at] Les appels d’outil sans Fonso ne peuvent pas faire ceci à destination d’une adresse e-mail de { $address }, quelle qu’elle soit : « { $what } »
               *[exact] Les appels d’outil sans Fonso ne peuvent pas faire ceci à destination de { $address } : « { $what } »
            }
    }
row_may_email = { $place ->
        [exact] { $address ->
                [missing] { $who } peut, sans vous demander, envoyer des e-mails depuis { $from } à une adresse qui n’est pas indiquée ici
               *[other] { $who } peut, sans vous demander, envoyer des e-mails depuis { $from } à { $address }
            }
        [everyone_at] { $address ->
                [missing] { $who } peut, sans vous demander, envoyer des e-mails depuis { $from } à n’importe quelle adresse d’un domaine qui n’est pas indiqué ici
               *[other] { $who } peut, sans vous demander, envoyer des e-mails depuis { $from } à n’importe quelle adresse de { $address }
            }
       *[anyone] { $who } peut, sans vous demander, envoyer des e-mails depuis { $from } à n’importe qui
    }
row_may_not_email = { $place ->
        [exact] { $address ->
                [missing] { $who } ne peut pas envoyer d’e-mails depuis { $from } à une adresse qui n’est pas indiquée ici
               *[other] { $who } ne peut pas envoyer d’e-mails depuis { $from } à { $address }
            }
        [everyone_at] { $address ->
                [missing] { $who } ne peut pas envoyer d’e-mails depuis { $from } à une adresse, quelle qu’elle soit, d’un domaine qui n’est pas indiqué ici
               *[other] { $who } ne peut pas envoyer d’e-mails depuis { $from } à une adresse de { $address }, quelle qu’elle soit
            }
       *[anyone] { $who } ne peut pas envoyer d’e-mails depuis { $from }, quel que soit le destinataire
    }
row_connections = Connexions « { $label } »
row_label_use = { $actions ->
        [one] { $connections ->
                [one] Peut utiliser { $actions } action sur { $connections } connexion.
                [many] Peut utiliser { $actions } action sur { $connections } de connexions.
               *[other] Peut utiliser { $actions } action sur { $connections } connexions.
            }
        [many] { $connections ->
                [one] Peut utiliser { $actions } d’actions sur { $connections } connexion.
                [many] Peut utiliser { $actions } d’actions sur { $connections } de connexions.
               *[other] Peut utiliser { $actions } d’actions sur { $connections } connexions.
            }
       *[other] { $connections ->
                [one] Peut utiliser { $actions } actions sur { $connections } connexion.
                [many] Peut utiliser { $actions } actions sur { $connections } de connexions.
               *[other] Peut utiliser { $actions } actions sur { $connections } connexions.
            }
    }
row_label_check = { $connections ->
        [one] Peut vérifier s’il y a des changements sur { $connections } connexion.
        [many] Peut vérifier s’il y a des changements sur { $connections } de connexions.
       *[other] Peut vérifier s’il y a des changements sur { $connections } connexions.
    }
row_label_events = { $connections ->
        [one] Peut lire ce qui s’est passé sur { $connections } connexion.
        [many] Peut lire ce qui s’est passé sur { $connections } de connexions.
       *[other] Peut lire ce qui s’est passé sur { $connections } connexions.
    }
row_web_search = Recherche web
row_code_search = Recherche de code sur GitHub
row_can_search_web = Peut faire des recherches sur le web.
row_can_search_code = Peut faire des recherches dans le code public sur GitHub.
row_paired_search_web = Peut faire des recherches sur le web
row_paired_search_code = Peut faire des recherches dans le code public
row_paired_read = Peut lire des données dans { $plugin }
row_paired_change = Peut faire des modifications dans { $plugin }
row_paired_never_search_web = Ne peut jamais faire de recherches sur le web
row_paired_never_search_code = Ne peut jamais faire de recherches dans le code public
row_paired_never_read = Ne peut jamais lire de données dans { $plugin }
row_paired_never_change = Ne peut jamais faire de modifications dans { $plugin }
row_bot_speak_heading = Écrire en tant que { $bot }
row_bot_speak = { $bot } peut commenter, examiner, modifier, fermer et rouvrir des issues et des pull requests, et y réagir. Il n’a aucun dépôt pour le moment.
row_bot_speak_on_heading = Écrire en tant que { $bot } dans { $repositories }
row_bot_speak_on = { $bot } peut commenter, examiner, modifier, fermer et rouvrir des issues et des pull requests dans { $repositories }, et y réagir.
row_bot_issues_heading = Créer des issues en tant que { $bot }
row_bot_issues = { $bot } peut ouvrir de nouvelles issues. Il n’a aucun dépôt pour le moment.
row_bot_issues_on = { $bot } peut ouvrir de nouvelles issues dans { $repositories }.
row_bot_pull_requests_heading = Créer des pull requests en tant que { $bot }
row_bot_pull_requests = { $bot } peut ouvrir de nouvelles pull requests. Il n’a aucun dépôt pour le moment.
row_bot_pull_requests_on = { $bot } peut ouvrir de nouvelles pull requests dans { $repositories }.
row_bot_default = Peut lire les issues et les commentaires, et ajouter des réactions, en tant que { $bot }
row_catching_up = { $computer ->
        [here] Pas encore valable : cet ordinateur est encore en train de recevoir les autorisations de vos autres ordinateurs. D’ici là, la question vous est posée.
        [unnamed] Pas encore valable : l’ordinateur est encore en train de recevoir les autorisations de vos autres ordinateurs. D’ici là, la question vous est posée.
       *[other] Pas encore valable : { $computer } est encore en train de recevoir les autorisations de vos autres ordinateurs. D’ici là, la question vous est posée.
    }
fonso_not_made_here = { $computer ->
        [here] Un Fonso qui vit maintenant sur cet ordinateur perdrait des données plus récentes avec cette sauvegarde, donc rien n’a été modifié.
        [unnamed] Un Fonso qui vit maintenant sur l’ordinateur concerné perdrait des données plus récentes avec cette sauvegarde, donc rien n’a été modifié.
       *[other] Un Fonso qui vit maintenant sur { $computer } perdrait des données plus récentes avec cette sauvegarde, donc rien n’a été modifié.
    }
    .help = Restaurez la sauvegarde sur un autre ordinateur, ou déplacez d’abord ce Fonso vers un autre ordinateur.
mail_limits_unknown = « { -service-connections } » vient de démarrer et ne sait pas encore quels e-mails ce Fonso peut utiliser.
    .help = Réessayez dans un instant.

ask_let_use_plugin = autoriser { $fonso } à utiliser { $plugin }
    .alone = Autoriser { $fonso } à utiliser { $plugin } ?
ask_stop_plugin = ne plus autoriser { $fonso } à utiliser { $plugin }
    .alone = Ne plus autoriser { $fonso } à utiliser { $plugin } ?
ask_let_use_tool = autoriser { $fonso } à utiliser l’outil « { $tool } » dans { $plugin } sans vous demander
    .alone = Autoriser { $fonso } à utiliser l’outil « { $tool } » dans { $plugin } sans vous demander ?
ask_let_email = autoriser { $fonso } à envoyer des e-mails à { $address } avec { $plugin } sans vous demander
    .alone = Autoriser { $fonso } à envoyer des e-mails à { $address } avec { $plugin } sans vous demander ?
ask_let_all_use_tool = autoriser tous les Fonsos qui utilisent { $plugin } à exécuter « { $tool } » sans vous demander
    .alone = Autoriser tous les Fonsos qui utilisent { $plugin } à exécuter « { $tool } » sans vous demander ?
ask_let_all_read = autoriser tout Fonso utilisant { $plugin } à s’en servir pour lire sans vous demander. Il vous demande encore avant de modifier
    .alone = Autoriser tout Fonso utilisant { $plugin } à s’en servir pour lire sans vous demander ? Il vous demande encore avant de modifier.
ask_unblock_tool = ne plus bloquer « { $tool } » dans { $plugin }. L’outil vous demande d’abord votre accord, sauf avec « Toujours autoriser »
    .alone = Ne plus bloquer « { $tool } » dans { $plugin } ? L’outil vous demande d’abord votre accord, sauf avec « Toujours autoriser ».
ask_add_server = ajouter le serveur MCP « { $plugin } » ({ $place }). Aucun Fonso ne peut encore l’utiliser
    .alone = Ajouter le serveur MCP « { $plugin } » ({ $place }) ? Aucun Fonso ne peut encore l’utiliser.
ask_add_server_for = ajouter le serveur MCP « { $plugin } » ({ $place }) pour { $fonsos }
    .alone = Ajouter le serveur MCP « { $plugin } » ({ $place }) pour { $fonsos } ?
ask_let_use_program = autoriser { $fonsos } à utiliser le programme local « { $plugin } » ({ $command })
    .alone = Autoriser { $fonsos } à utiliser le programme local « { $plugin } » ({ $command }) ?
ask_accept_program = accepter le programme local modifié « { $plugin } » ({ $command })
    .alone = Accepter le programme local modifié « { $plugin } » ({ $command }) ?
ask_accept_program_for = accepter le programme local modifié « { $plugin } » ({ $command }) pour { $fonsos }
    .alone = Accepter le programme local modifié « { $plugin } » ({ $command }) pour { $fonsos } ?
ask_accept_program_and_tools = accepter le programme local modifié « { $plugin } » ({ $command }) et approuver { $count ->
        [one] { $count } outil
        [many] { $count } d’outils
       *[other] { $count } outils
    }
    .alone = Accepter le programme local modifié « { $plugin } » ({ $command }) et approuver { $count ->
        [one] { $count } outil
        [many] { $count } d’outils
       *[other] { $count } outils
    } ?
ask_approve_tools = approuver { $tools ->
        [one] l’outil « { $tools } »
       *[other] les outils { $tools }
    } dans « { $plugin } »
    .alone = Approuver { $tools ->
        [one] l’outil « { $tools } »
       *[other] les outils { $tools }
    } dans « { $plugin } » ?
ask_turn_on_tool = réactiver l’outil « { $tool } » dans { $plugin }
    .alone = Réactiver l’outil « { $tool } » dans { $plugin } ?
ask_mark_read = marquer « { $tool } » dans { $plugin } comme outil qui ne fait que lire. L’outil ne vous demande pas avant
    .alone = Marquer « { $tool } » dans { $plugin } comme outil qui ne fait que lire ? L’outil ne vous demande pas avant.
ask_turn_on_and_mark_read = réactiver l’outil « { $tool } » dans { $plugin } et le marquer comme un outil qui ne fait que lire
    .alone = Réactiver l’outil « { $tool } » dans { $plugin } et le marquer comme un outil qui ne fait que lire ?
ask_remove_server = retirer le serveur MCP « { $plugin } » et toutes ses autorisations
    .alone = Retirer le serveur MCP « { $plugin } » et toutes ses autorisations ?
ask_take_back_tool = révoquer l’autorisation donnée à { $fonso } d’utiliser l’outil « { $tool } » dans { $plugin } sans vous demander
    .alone = Révoquer l’autorisation donnée à { $fonso } d’utiliser l’outil « { $tool } » dans { $plugin } sans vous demander ?
ask_take_back_email = révoquer l’autorisation donnée à { $fonso } d’envoyer des e-mails à { $address } sans vous demander
    .alone = Révoquer l’autorisation donnée à { $fonso } d’envoyer des e-mails à { $address } sans vous demander ?
ask_lift_deny = autoriser à nouveau { $fonso } à utiliser l’outil « { $tool } » dans { $plugin }. Vous l’aviez interdit
    .alone = Autoriser à nouveau { $fonso } à utiliser l’outil « { $tool } » dans { $plugin } ? Vous l’aviez interdit.
ask_lift_deny_email = autoriser à nouveau { $fonso } à envoyer des e-mails à { $address }. Vous l’aviez interdit
    .alone = Autoriser à nouveau { $fonso } à envoyer des e-mails à { $address } ? Vous l’aviez interdit.
ask_remove_unreadable = retirer une autorisation que « { -service-connections } » n’a pas pu lire
    .alone = Retirer une autorisation que « { -service-connections } » n’a pas pu lire ?
