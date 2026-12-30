brought_back = { $computer ->
     [here] Cet ordinateur a été restauré
     [unnamed] Cet ordinateur a été restauré
    *[other] { $computer } a été restauré
    }
choose = Ses automatisations sont désactivées. Choisissez si vous souhaitez les réactiver.
off = Ses automatisations sont désactivées.
zero = Il n’y a aucune automatisation à réactiver.
can_go_on_label = Automatisations qui peuvent reprendre
reminders_label = Rappels à vérifier
switch_back_on = En réactiver { NUMBER($count) }
keep_all_off = Toutes les laisser désactivées
done = Terminé
advice = Si vous les réactivez, elles reprendront à partir de maintenant. Les exécutions manquées ne sont pas rattrapées. Vous pouvez aussi réactiver les automatisations une par une plus tard.

changed = La situation a changé depuis votre dernière consultation. Vérifiez à nouveau.
checking = Vérification de votre choix.
confirmed_on = Choix enregistré : réactiver.
confirmed_off = Choix enregistré : toutes les laisser désactivées.
unconfirmed = Impossible de confirmer quel choix a été enregistré.
check_again = Vérifier à nouveau
not_sent = Votre choix n’a pas été envoyé.
refused = L’ordinateur n’a pas accepté votre choix.

can_go_on_title = Peuvent reprendre
can_go_on_intro = { $computer ->
     [here] Désactivées depuis la restauration de cet ordinateur. Si vous les réactivez, elles reprendront à partir de maintenant.
     [unnamed] Désactivées depuis la restauration de cet ordinateur. Si vous les réactivez, elles reprendront à partir de maintenant.
    *[other] Désactivées depuis la restauration de { $computer }. Si vous les réactivez, elles reprendront à partir de maintenant.
    }
some_not_listed = { $count ->
     [1] Elle ne peut pas être affichée ici. Le bouton la réactive quand même.
    *[other] Seulement { NUMBER($shown) } sur { NUMBER($count) } peuvent être affichées ici. Le bouton réactive les { NUMBER($count) }.
    }
row_off = { $computer ->
     [here] Désactivée depuis la restauration de cet ordinateur
     [unnamed] Désactivée depuis la restauration de cet ordinateur
    *[other] Désactivée depuis la restauration de { $computer }
    }

reminders_intro = { $computer ->
     [here] Ils étaient prévus pour avant la restauration de cet ordinateur. Ils ne reviendront pas d’eux-mêmes.
     [unnamed] Ils étaient prévus pour avant la restauration de cet ordinateur. Ils ne reviendront pas d’eux-mêmes.
    *[other] Ils étaient prévus pour avant la restauration de { $computer }. Ils ne reviendront pas d’eux-mêmes.
    }
incomplete = Cette liste est incomplète.
reminder_named = Rappel pour { $agent } · { $moment }
reminder = Rappel · { $moment }
not_started = La sauvegarde n’indique aucun lancement. L’ancien ordinateur a peut-être envoyé le rappel plus tard.
started_unknown = L’exécution a commencé, mais la sauvegarde ne contient aucun résultat. Vous avez peut-être déjà reçu le rappel.
outcome_unknown = La sauvegarde n’indique pas ce qu’il est advenu de ce rappel.
