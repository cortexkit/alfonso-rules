certificate_expired = { $host ->
        [missing] Le certificat d’un serveur a expiré ou n’est pas encore valable.
       *[other] Le certificat de { $host } a expiré ou n’est pas encore valable.
    }
    .help = { $computer ->
        [here] Vérifiez que la date et l’heure de cet ordinateur sont justes. Si elles le sont, la personne qui gère le serveur doit renouveler le certificat.
        [unnamed] Vérifiez que la date et l’heure de l’ordinateur sont justes. Si elles le sont, la personne qui gère le serveur doit renouveler le certificat.
       *[other] Vérifiez que la date et l’heure de { $computer } sont justes. Si elles le sont, la personne qui gère le serveur doit renouveler le certificat.
    }
certificate_not_trusted = { $host ->
        [missing] La connexion a échoué : l’ordinateur ne fait pas confiance au certificat d’un serveur.
       *[other] La connexion à { $host } a échoué : l’ordinateur ne fait pas confiance à son certificat.
    }
    .help = { $computer ->
        [here] Si votre réseau ou un antivirus inspecte les connexions, cet ordinateur doit aussi faire confiance à son certificat. La personne qui gère votre réseau peut s’en occuper.
        [unnamed] Si votre réseau ou un antivirus inspecte les connexions, l’ordinateur doit aussi faire confiance à son certificat. La personne qui gère votre réseau peut s’en occuper.
       *[other] Si votre réseau ou un antivirus inspecte les connexions, { $computer } doit aussi faire confiance à son certificat. La personne qui gère votre réseau peut s’en occuper.
    }
certificate_wrong_address = { $host ->
        [missing] Le certificat d’un serveur est fait pour une autre adresse.
       *[other] Le certificat de { $host } est fait pour une autre adresse.
    }
    .help = Vérifiez l’adresse. Si elle est juste, la personne qui gère le serveur doit corriger le certificat.
no_secure_connection = { $host ->
        [missing] Aucune connexion sécurisée n’a pu être établie.
       *[other] Aucune connexion sécurisée à { $host } n’a pu être établie.
    }
    .help = Vérifiez la connexion internet, puis réessayez.
proxy_needs_sign_in = { $host ->
        [missing] Le proxy de votre réseau demande de se connecter avec un compte, donc aucune connexion n’est possible.
       *[other] Le proxy { $host } demande de se connecter avec un compte, donc aucune connexion n’est possible.
    }
    .help = Vérifiez le nom et le mot de passe dans les réglages du proxy ou demandez à la personne qui gère votre réseau.
proxy_not_usable = { $host ->
        [missing] { -cortexkit } ne peut pas utiliser le réglage du proxy qui est enregistré.
       *[other] { -cortexkit } ne peut pas utiliser le réglage enregistré pour le proxy { $host }.
    }
    .help = Vérifiez les réglages du proxy ou demandez à la personne qui gère votre réseau.
proxy_refused = { $host ->
        [missing] Le proxy de votre réseau ne laisse pas passer cette connexion.
       *[other] Le proxy { $host } ne laisse pas passer cette connexion.
    }
    .help = Demandez à la personne qui gère votre réseau de l’autoriser.
proxy_unreachable = { $host ->
        [missing] Le proxy de votre réseau ne répond pas, donc aucune connexion n’est possible.
       *[other] Le proxy { $host } ne répond pas, donc aucune connexion n’est possible.
    }
    .help = Vérifiez son adresse dans les réglages du proxy ou demandez à la personne qui gère votre réseau.
