settings_waits = { $home ->
    [unnamed] L’ordinateur vous interrogera une fois sur { WORDS($device, -this-device) }
   *[other] { $home } vous interrogera une fois sur { WORDS($device, -this-device) }
}
settings_waits_then = { $home ->
    [unnamed] Répondez ici, puis autorisez { WORDS($device, -this-device) } à approuver sur l’ordinateur. Votre réponse ne comptera qu’ensuite.
   *[other] Répondez ici, puis autorisez { WORDS($device, -this-device) } à approuver sur { $home }. Votre réponse ne comptera qu’ensuite.
}
settings_not_listed = { $home ->
    [unnamed] { WORDS($device, -this-device-first) } ne permet pas d’approuver sur l’ordinateur
   *[other] { WORDS($device, -this-device-first) } ne permet pas d’approuver sur { $home }
}
settings_not_listed_there = { $home ->
    [unnamed] L’ordinateur n’accepte pas les réponses de { WORDS($device, -this-device) }. Approuvez ou annulez cette modification directement sur l’ordinateur.
   *[other] { $home } n’accepte pas les réponses de { WORDS($device, -this-device) }. Approuvez ou annulez cette modification directement sur { $home }.
}
settings_open_computer = { $home ->
    [unnamed] { WORDS($device, -this-device-first) } sur l’ordinateur
   *[other] { WORDS($device, -this-device-first) } sur { $home }
}
verify_there = { $home ->
    [unnamed] Confirmez cela sur l’ordinateur
   *[other] Confirmez cela sur { $home }
}
verify_waits = { $home ->
    [unnamed] L’ordinateur n’a pas encore autorisé les approbations de { WORDS($device, -this-device) }. Un oui donné ici ne compte donc pas.
   *[other] { $home } n’a pas encore autorisé les approbations de { WORDS($device, -this-device) }. Un oui donné ici ne compte donc pas.
}
verify_not_listed = { $home ->
    [unnamed] L’ordinateur n’accepte pas les approbations de { WORDS($device, -this-device) }. Un oui donné ici ne compte donc pas.
   *[other] { $home } n’accepte pas les approbations de { WORDS($device, -this-device) }. Un oui donné ici ne compte donc pas.
}
computer_not_listed = { $home ->
    [unnamed] L’ordinateur n’accepte pas les approbations de { WORDS($device, -this-device) }
   *[other] { $home } n’accepte pas les approbations de { WORDS($device, -this-device) }
}
computer_not_listed_then = { $home ->
    [unnamed] Confirmez les modifications de réglages et les demandes « Confirmez que c’est vous » directement sur l’ordinateur. Si vous redemandez, l’ordinateur vous interrogera une fois de plus après la prochaine approbation de { WORDS($device, -this-device) }.
   *[other] Confirmez les modifications de réglages et les demandes « Confirmez que c’est vous » directement sur { $home }. Si vous redemandez, { $home } vous interrogera une fois de plus après la prochaine approbation de { WORDS($device, -this-device) }.
}
ask_again = Redemander
ask_again_refused = { $home ->
    [unnamed] Cela n’a pas réussi. Rien n’a changé sur l’ordinateur.
   *[other] Cela n’a pas réussi. Rien n’a changé sur { $home }.
}
ask_again_unknown = On ne sait pas si cela a réussi.

vault_waits = { $home ->
    [unnamed] Vous ne pouvez pas encore utiliser les secrets de ce coffre depuis { WORDS($device, -this-device) }. Sur l’ordinateur où se trouve le coffre, ouvrez la page « Ordinateurs » dans Alfonso pour autoriser l’accès depuis { WORDS($device, -this-device) }, ou exécutez la commande ci-dessous.
   *[other] Vous ne pouvez pas encore utiliser les secrets du coffre de { $home } depuis { WORDS($device, -this-device) }. Sur { $home }, ouvrez la page « Ordinateurs » dans Alfonso pour autoriser l’accès depuis { WORDS($device, -this-device) }, ou exécutez la commande ci-dessous.
}
