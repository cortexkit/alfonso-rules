may_not_do = { $subject ->
    [missing] { $holder ->
        [every_fonso] Aucun Fonso ne peut faire ceci : « { $what } ».
        [project] Aucun Fonso du projet « { $project } » ne peut faire ceci : « { $what } ».
       *[fonso] { $fonso } ne peut pas faire ceci : « { $what } ».
    }
   *[other] { $holder ->
        [every_fonso] Aucun Fonso ne peut faire ceci avec « { $subject } » : « { $what } ».
        [project] Aucun Fonso du projet « { $project } » ne peut faire ceci avec « { $subject } » : « { $what } ».
       *[fonso] { $fonso } ne peut pas faire ceci avec « { $subject } » : « { $what } ».
    }
}

may_not_do_at = { $subject ->
    [missing] { $holder ->
        [every_fonso] { $site ->
            [host] Aucun Fonso ne peut faire ceci sur { $host } : « { $what } ».
            [domain] Aucun Fonso ne peut faire ceci sur { $domain } ou l’un de ses sous-domaines : « { $what } ».
           *[public] Aucun Fonso ne peut faire ceci sur un site web public, quel qu’il soit : « { $what } ».
        }
        [project] { $site ->
            [host] Aucun Fonso du projet « { $project } » ne peut faire ceci sur { $host } : « { $what } ».
            [domain] Aucun Fonso du projet « { $project } » ne peut faire ceci sur { $domain } ou l’un de ses sous-domaines : « { $what } ».
           *[public] Aucun Fonso du projet « { $project } » ne peut faire ceci sur un site web public, quel qu’il soit : « { $what } ».
        }
       *[fonso] { $site ->
            [host] { $fonso } ne peut pas faire ceci sur { $host } : « { $what } ».
            [domain] { $fonso } ne peut pas faire ceci sur { $domain } ou l’un de ses sous-domaines : « { $what } ».
           *[public] { $fonso } ne peut pas faire ceci sur un site web public, quel qu’il soit : « { $what } ».
        }
    }
   *[other] { $holder ->
        [every_fonso] { $site ->
            [host] Aucun Fonso ne peut faire ceci avec « { $subject } » sur { $host } : « { $what } ».
            [domain] Aucun Fonso ne peut faire ceci avec « { $subject } » sur { $domain } ou l’un de ses sous-domaines : « { $what } ».
           *[public] Aucun Fonso ne peut faire ceci avec « { $subject } » sur un site web public, quel qu’il soit : « { $what } ».
        }
        [project] { $site ->
            [host] Aucun Fonso du projet « { $project } » ne peut faire ceci avec « { $subject } » sur { $host } : « { $what } ».
            [domain] Aucun Fonso du projet « { $project } » ne peut faire ceci avec « { $subject } » sur { $domain } ou l’un de ses sous-domaines : « { $what } ».
           *[public] Aucun Fonso du projet « { $project } » ne peut faire ceci avec « { $subject } » sur un site web public, quel qu’il soit : « { $what } ».
        }
       *[fonso] { $site ->
            [host] { $fonso } ne peut pas faire ceci avec « { $subject } » sur { $host } : « { $what } ».
            [domain] { $fonso } ne peut pas faire ceci avec « { $subject } » sur { $domain } ou l’un de ses sous-domaines : « { $what } ».
           *[public] { $fonso } ne peut pas faire ceci avec « { $subject } » sur un site web public, quel qu’il soit : « { $what } ».
        }
    }
}

may_not_do_on = { $subject ->
    [missing] { $holder ->
        [every_fonso] Aucun Fonso ne peut faire ceci sur « { $resource } » : « { $what } ».
        [project] Aucun Fonso du projet « { $project } » ne peut faire ceci sur « { $resource } » : « { $what } ».
       *[fonso] { $fonso } ne peut pas faire ceci sur « { $resource } » : « { $what } ».
    }
   *[other] { $holder ->
        [every_fonso] Aucun Fonso ne peut faire ceci avec « { $subject } » sur « { $resource } » : « { $what } ».
        [project] Aucun Fonso du projet « { $project } » ne peut faire ceci avec « { $subject } » sur « { $resource } » : « { $what } ».
       *[fonso] { $fonso } ne peut pas faire ceci avec « { $subject } » sur « { $resource } » : « { $what } ».
    }
}

may_not_do_to = { $subject ->
    [missing] { $holder ->
        [every_fonso] { $to ->
            [address] Aucun Fonso ne peut faire ceci à destination de { $address } : « { $what } ».
            [domain] Aucun Fonso ne peut faire ceci à destination d’une adresse de { $domain } : « { $what } ».
           *[anyone] Aucun Fonso ne peut faire ceci, quel que soit le destinataire : « { $what } ».
        }
        [project] { $to ->
            [address] Aucun Fonso du projet « { $project } » ne peut faire ceci à destination de { $address } : « { $what } ».
            [domain] Aucun Fonso du projet « { $project } » ne peut faire ceci à destination d’une adresse de { $domain } : « { $what } ».
           *[anyone] Aucun Fonso du projet « { $project } » ne peut faire ceci, quel que soit le destinataire : « { $what } ».
        }
       *[fonso] { $to ->
            [address] { $fonso } ne peut pas faire ceci à destination de { $address } : « { $what } ».
            [domain] { $fonso } ne peut pas faire ceci à destination d’une adresse de { $domain } : « { $what } ».
           *[anyone] { $fonso } ne peut pas faire ceci, quel que soit le destinataire : « { $what } ».
        }
    }
   *[other] { $holder ->
        [every_fonso] { $to ->
            [address] Aucun Fonso ne peut faire ceci avec « { $subject } » à destination de { $address } : « { $what } ».
            [domain] Aucun Fonso ne peut faire ceci avec « { $subject } » à destination d’une adresse de { $domain } : « { $what } ».
           *[anyone] Aucun Fonso ne peut faire ceci avec « { $subject } », quel que soit le destinataire : « { $what } ».
        }
        [project] { $to ->
            [address] Aucun Fonso du projet « { $project } » ne peut faire ceci avec « { $subject } » à destination de { $address } : « { $what } ».
            [domain] Aucun Fonso du projet « { $project } » ne peut faire ceci avec « { $subject } » à destination d’une adresse de { $domain } : « { $what } ».
           *[anyone] Aucun Fonso du projet « { $project } » ne peut faire ceci avec « { $subject } », quel que soit le destinataire : « { $what } ».
        }
       *[fonso] { $to ->
            [address] { $fonso } ne peut pas faire ceci avec « { $subject } » à destination de { $address } : « { $what } ».
            [domain] { $fonso } ne peut pas faire ceci avec « { $subject } » à destination d’une adresse de { $domain } : « { $what } ».
           *[anyone] { $fonso } ne peut pas faire ceci avec « { $subject } », quel que soit le destinataire : « { $what } ».
        }
    }
}

may_not_email = { $subject ->
    [missing] { $holder ->
        [every_fonso] { $to ->
            [address] Aucun Fonso ne peut envoyer d’e-mails à { $address }.
            [domain] Aucun Fonso ne peut envoyer d’e-mails à une adresse de { $domain }.
           *[anyone] Aucun Fonso ne peut envoyer d’e-mails, quel que soit le destinataire.
        }
        [project] { $to ->
            [address] Aucun Fonso du projet « { $project } » ne peut envoyer d’e-mails à { $address }.
            [domain] Aucun Fonso du projet « { $project } » ne peut envoyer d’e-mails à une adresse de { $domain }.
           *[anyone] Aucun Fonso du projet « { $project } » ne peut envoyer d’e-mails, quel que soit le destinataire.
        }
       *[fonso] { $to ->
            [address] { $fonso } ne peut pas envoyer d’e-mails à { $address }.
            [domain] { $fonso } ne peut pas envoyer d’e-mails à une adresse de { $domain }.
           *[anyone] { $fonso } ne peut pas envoyer d’e-mails, quel que soit le destinataire.
        }
    }
   *[other] { $holder ->
        [every_fonso] { $to ->
            [address] Aucun Fonso ne peut envoyer d’e-mails avec « { $subject } » à { $address }.
            [domain] Aucun Fonso ne peut envoyer d’e-mails avec « { $subject } » à une adresse de { $domain }.
           *[anyone] Aucun Fonso ne peut envoyer d’e-mails avec « { $subject } », quel que soit le destinataire.
        }
        [project] { $to ->
            [address] Aucun Fonso du projet « { $project } » ne peut envoyer d’e-mails avec « { $subject } » à { $address }.
            [domain] Aucun Fonso du projet « { $project } » ne peut envoyer d’e-mails avec « { $subject } » à une adresse de { $domain }.
           *[anyone] Aucun Fonso du projet « { $project } » ne peut envoyer d’e-mails avec « { $subject } », quel que soit le destinataire.
        }
       *[fonso] { $to ->
            [address] { $fonso } ne peut pas envoyer d’e-mails avec « { $subject } » à { $address }.
            [domain] { $fonso } ne peut pas envoyer d’e-mails avec « { $subject } » à une adresse de { $domain }.
           *[anyone] { $fonso } ne peut pas envoyer d’e-mails avec « { $subject } », quel que soit le destinataire.
        }
    }
}

may_not_open = { $subject ->
    [missing] { $holder ->
        [every_fonso] { $site ->
            [host] Aucun Fonso ne peut ouvrir { $host }.
            [domain] Aucun Fonso ne peut ouvrir { $domain } ni ses sous-domaines.
           *[public] Aucun Fonso ne peut ouvrir de site web public.
        }
        [project] { $site ->
            [host] Aucun Fonso du projet « { $project } » ne peut ouvrir { $host }.
            [domain] Aucun Fonso du projet « { $project } » ne peut ouvrir { $domain } ni ses sous-domaines.
           *[public] Aucun Fonso du projet « { $project } » ne peut ouvrir de site web public.
        }
       *[fonso] { $site ->
            [host] { $fonso } ne peut pas ouvrir { $host }.
            [domain] { $fonso } ne peut pas ouvrir { $domain } ni ses sous-domaines.
           *[public] { $fonso } ne peut pas ouvrir de site web public.
        }
    }
   *[other] { $holder ->
        [every_fonso] { $site ->
            [host] Aucun Fonso ne peut ouvrir { $host } avec « { $subject } ».
            [domain] Aucun Fonso ne peut ouvrir { $domain } ni ses sous-domaines avec « { $subject } ».
           *[public] Aucun Fonso ne peut ouvrir de site web public avec « { $subject } ».
        }
        [project] { $site ->
            [host] Aucun Fonso du projet « { $project } » ne peut ouvrir { $host } avec « { $subject } ».
            [domain] Aucun Fonso du projet « { $project } » ne peut ouvrir { $domain } ni ses sous-domaines avec « { $subject } ».
           *[public] Aucun Fonso du projet « { $project } » ne peut ouvrir de site web public avec « { $subject } ».
        }
       *[fonso] { $site ->
            [host] { $fonso } ne peut pas ouvrir { $host } avec « { $subject } ».
            [domain] { $fonso } ne peut pas ouvrir { $domain } ni ses sous-domaines avec « { $subject } ».
           *[public] { $fonso } ne peut pas ouvrir de site web public avec « { $subject } ».
        }
    }
}

may_not_use = { $holder ->
    [every_fonso] Aucun Fonso ne peut utiliser « { $subject } ».
    [project] Aucun Fonso du projet « { $project } » ne peut utiliser « { $subject } ».
   *[fonso] { $fonso } ne peut pas utiliser « { $subject } ».
}

may_not_use_on = { $holder ->
    [every_fonso] Aucun Fonso ne peut utiliser « { $subject } » sur « { $resource } ».
    [project] Aucun Fonso du projet « { $project } » ne peut utiliser « { $subject } » sur « { $resource } ».
   *[fonso] { $fonso } ne peut pas utiliser « { $subject } » sur « { $resource } ».
}
