# Labels on the saved key card and its edit page. “Replace” changes only the value, not the websites.
edit = Modifier…
websites = Sites web
key = Clé
add = Ajouter un site web…
remove = Retirer
cancel = Annuler
save_websites = Enregistrer les sites web
replace = Remplacer…
replace_key = Remplacer la clé
saved = Enregistrée
never_shown = La clé n’est jamais affichée.
current_websites = Sites web actuellement enregistrés
# These titles may name the saved key. $name is a name chosen by the person, not a website or a value.
edit_named = Modifier { $name }
edit_unnamed = Modifier la clé
new_key = Nouvelle clé
new_password = Nouveau mot de passe
new_key_for = Nouvelle clé pour { $name }
new_password_for = Nouveau mot de passe pour { $name }
# The new value replaces the old one; $name is the computer's display name, supplied by the app.
goes_everywhere = Remplace l’ancienne valeur sur tous vos ordinateurs.
goes_here = Remplace l’ancienne valeur sur l’ordinateur associé.
goes_named = Remplace l’ancienne valeur sur { $name }.
# Websites added or removed by the current draft. A Fonso is a person, not software referred to as “it”.
sites_added = Les Fonsos demandent votre accord avant d’utiliser la clé sur un nouveau site.
sites_removed = Les Fonsos ne peuvent plus utiliser la clé sur les sites retirés.
sites_removed_shared = Les Fonsos ne peuvent plus utiliser la clé sur les sites retirés. Cela s’applique aux autres ordinateurs dès qu’ils reçoivent la modification.
question_too_long = Ajoutez moins de sites à la fois.
# Field errors, shown right under the address or value the person entered.
website_empty = Saisissez un site web.
address_space = Retirez les espaces et les sauts de ligne de l’adresse.
address_https = Utilisez une adresse HTTPS.
address_user = Retirez le nom d’utilisateur de l’adresse.
address_question = Retirez le point d’interrogation et ce qui suit.
address_fragment = Retirez le signe # et ce qui suit.
address_form = Vérifiez l’adresse du site.
address_long = Cette adresse est trop longue.
address_star = Vérifiez l’emplacement de l’astérisque.
address_public = Un astérisque ne peut pas couvrir des noms de domaine que tout le monde peut réserver.
address_port = Vérifiez le numéro de port.
address_login_port = Retirez le port de l’adresse de cette connexion.
address_use_name = Utilisez le nom du site plutôt que son adresse IP.
address_number = Vérifiez l’adresse IP.
address_number_refused = Cette adresse IP ne peut pas être utilisée.
address_twice = Ce site figure déjà dans la liste.
value_long = La nouvelle valeur est trop longue.
# The old copy on another computer. $computer, $first and $second name computers, or stand for an unnamed computer.
another_computer = un autre ordinateur
another_computer_start = Un autre ordinateur
awaits = Modification en cours… En attente de { $computer }.
behind_one = { $computer } a encore l’ancienne valeur.
behind_two = { $first } et { $second } ont encore l’ancienne valeur.
behind_many = { NUMBER($count) } ordinateurs ont encore l’ancienne valeur.
# The permission no longer covers everything this key can do. $sites is a list of addresses.
only_on = Uniquement sur { $sites }
no_coverage = Sur aucun site désormais
# A missing answer is not proof of failure or success. A changed notice is only for a known change.
changed = Cette clé a changé. Vérifiez-la avant d’enregistrer.
websites_stay = Vos modifications sont toujours dans les champs des sites.
value_stays = La nouvelle valeur est toujours dans le champ.
missing = Cette clé n’existe plus.
not_reached = La demande n’est pas arrivée au coffre.
unclear = On ne sait pas si la modification a été enregistrée. Vérifiez avant de réessayer.
left_unclear = On ne sait pas si la modification a été enregistrée avant que vous quittiez la page.
# These refusals prove no change on this attempt. More vault reasons come from the shared cause words.
refused = « { -credential-vault } » n’a pas pu enregistrer la modification. Rien n’a changé. Vous pouvez réessayer.
last_website = Une clé doit avoir au moins un site web.
limits = Le coffre n’a pas pu enregistrer autant de sites ou une adresse aussi longue.
multi_host_off = Ce coffre n’autorise pas l’utilisation d’une clé sur plusieurs sites.
basic_off = Ce coffre n’autorise pas l’authentification Basic pour cette modification.
ports_off = Ce coffre ne peut pas enregistrer de clé pour ce port ou cette adresse IP.
home_elsewhere = Modifiez cette clé sur l’ordinateur qui la conserve.
home_incomplete = { $computer ->
        [unnamed] L’ordinateur associé n’est pas prêt à modifier les clés enregistrées.
       *[other] { $computer } n’est pas prêt à modifier les clés enregistrées.
    }
update_phone = Mettez Alfonso à jour sur ce téléphone avant de réessayer.
not_paired = Ce téléphone n’est plus associé à l’ordinateur.
pairing_unavailable = Le coffre n’a pas pu vérifier l’association de ce téléphone.
not_attested = Cette version d’Alfonso ne peut pas modifier de clés depuis un téléphone.
sync_off = { $computer ->
        [unnamed] L’ordinateur associé ne peut pas partager les modifications des clés enregistrées pour le moment.
       *[other] { $computer } ne peut pas partager les modifications des clés enregistrées pour le moment.
    }
no_connection = Pas de connexion.
read_only = Ce téléphone ne peut pas modifier les clés dans ce coffre.
different_versions = Choisissez la copie à conserver avant de modifier cette clé.

# These permissions and automations will use the replacement value. “At least” excludes any counts on other computers.
# For the combined lines, $count is permissions and $other_count is automations.
keeps_permissions = { $count ->
        [one] { NUMBER($count) } autorisation reste en place et utilise la nouvelle clé.
       *[other] { NUMBER($count) } autorisations restent en place et utilisent la nouvelle clé.
    }
keeps_automations = { $count ->
        [one] { NUMBER($count) } automatisation reste en place et utilise la nouvelle clé.
       *[other] { NUMBER($count) } automatisations restent en place et utilisent la nouvelle clé.
    }
keeps_both = { $count ->
        [one] { NUMBER($count) } autorisation
       *[other] { NUMBER($count) } autorisations
    } et { $other_count ->
        [one] { NUMBER($other_count) } automatisation
       *[other] { NUMBER($other_count) } automatisations
    } restent en place et utilisent la nouvelle clé.
keeps_at_least_permissions = { $count ->
        [one] Au moins { NUMBER($count) } autorisation reste en place et utilise la nouvelle clé.
       *[other] Au moins { NUMBER($count) } autorisations restent en place et utilisent la nouvelle clé.
    }
keeps_at_least_automations = { $count ->
        [one] Au moins { NUMBER($count) } automatisation reste en place et utilise la nouvelle clé.
       *[other] Au moins { NUMBER($count) } automatisations restent en place et utilisent la nouvelle clé.
    }
keeps_at_least_both = Au moins { $count ->
        [one] { NUMBER($count) } autorisation
       *[other] { NUMBER($count) } autorisations
    } et { $other_count ->
        [one] { NUMBER($other_count) } automatisation
       *[other] { NUMBER($other_count) } automatisations
    } restent en place et utilisent la nouvelle clé.
