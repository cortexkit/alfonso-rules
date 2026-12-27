may_not_do = { $subject ->
    [missing] { $holder ->
        [every_fonso] Kein Fonso darf Folgendes tun: „{ $what }“.
        [project] Kein Fonso im Projekt „{ $project }“ darf Folgendes tun: „{ $what }“.
       *[fonso] { $fonso } darf Folgendes nicht tun: „{ $what }“.
    }
   *[other] { $holder ->
        [every_fonso] Kein Fonso darf Folgendes mit „{ $subject }“ tun: „{ $what }“.
        [project] Kein Fonso im Projekt „{ $project }“ darf Folgendes mit „{ $subject }“ tun: „{ $what }“.
       *[fonso] { $fonso } darf Folgendes mit „{ $subject }“ nicht tun: „{ $what }“.
    }
}

may_not_do_at = { $subject ->
    [missing] { $holder ->
        [every_fonso] { $site ->
            [host] Kein Fonso darf Folgendes auf { $host } tun: „{ $what }“.
            [domain] Kein Fonso darf Folgendes auf { $domain } oder einer Subdomain davon tun: „{ $what }“.
           *[public] Kein Fonso darf Folgendes auf irgendeiner öffentlichen Website tun: „{ $what }“.
        }
        [project] { $site ->
            [host] Kein Fonso im Projekt „{ $project }“ darf Folgendes auf { $host } tun: „{ $what }“.
            [domain] Kein Fonso im Projekt „{ $project }“ darf Folgendes auf { $domain } oder einer Subdomain davon tun: „{ $what }“.
           *[public] Kein Fonso im Projekt „{ $project }“ darf Folgendes auf irgendeiner öffentlichen Website tun: „{ $what }“.
        }
       *[fonso] { $site ->
            [host] { $fonso } darf Folgendes auf { $host } nicht tun: „{ $what }“.
            [domain] { $fonso } darf Folgendes auf { $domain } oder einer Subdomain davon nicht tun: „{ $what }“.
           *[public] { $fonso } darf Folgendes auf irgendeiner öffentlichen Website nicht tun: „{ $what }“.
        }
    }
   *[other] { $holder ->
        [every_fonso] { $site ->
            [host] Kein Fonso darf Folgendes mit „{ $subject }“ auf { $host } tun: „{ $what }“.
            [domain] Kein Fonso darf Folgendes mit „{ $subject }“ auf { $domain } oder einer Subdomain davon tun: „{ $what }“.
           *[public] Kein Fonso darf Folgendes mit „{ $subject }“ auf irgendeiner öffentlichen Website tun: „{ $what }“.
        }
        [project] { $site ->
            [host] Kein Fonso im Projekt „{ $project }“ darf Folgendes mit „{ $subject }“ auf { $host } tun: „{ $what }“.
            [domain] Kein Fonso im Projekt „{ $project }“ darf Folgendes mit „{ $subject }“ auf { $domain } oder einer Subdomain davon tun: „{ $what }“.
           *[public] Kein Fonso im Projekt „{ $project }“ darf Folgendes mit „{ $subject }“ auf irgendeiner öffentlichen Website tun: „{ $what }“.
        }
       *[fonso] { $site ->
            [host] { $fonso } darf Folgendes mit „{ $subject }“ auf { $host } nicht tun: „{ $what }“.
            [domain] { $fonso } darf Folgendes mit „{ $subject }“ auf { $domain } oder einer Subdomain davon nicht tun: „{ $what }“.
           *[public] { $fonso } darf Folgendes mit „{ $subject }“ auf irgendeiner öffentlichen Website nicht tun: „{ $what }“.
        }
    }
}

may_not_do_on = { $subject ->
    [missing] { $holder ->
        [every_fonso] Kein Fonso darf Folgendes bei „{ $resource }“ tun: „{ $what }“.
        [project] Kein Fonso im Projekt „{ $project }“ darf Folgendes bei „{ $resource }“ tun: „{ $what }“.
       *[fonso] { $fonso } darf Folgendes bei „{ $resource }“ nicht tun: „{ $what }“.
    }
   *[other] { $holder ->
        [every_fonso] Kein Fonso darf Folgendes mit „{ $subject }“ bei „{ $resource }“ tun: „{ $what }“.
        [project] Kein Fonso im Projekt „{ $project }“ darf Folgendes mit „{ $subject }“ bei „{ $resource }“ tun: „{ $what }“.
       *[fonso] { $fonso } darf Folgendes mit „{ $subject }“ bei „{ $resource }“ nicht tun: „{ $what }“.
    }
}

may_not_do_to = { $subject ->
    [missing] { $holder ->
        [every_fonso] { $to ->
            [address] Kein Fonso darf Folgendes tun, wenn es an { $address } geht: „{ $what }“.
            [domain] Kein Fonso darf Folgendes tun, wenn es an eine Adresse bei { $domain } geht: „{ $what }“.
           *[anyone] Kein Fonso darf Folgendes tun, egal an wen es geht: „{ $what }“.
        }
        [project] { $to ->
            [address] Kein Fonso im Projekt „{ $project }“ darf Folgendes tun, wenn es an { $address } geht: „{ $what }“.
            [domain] Kein Fonso im Projekt „{ $project }“ darf Folgendes tun, wenn es an eine Adresse bei { $domain } geht: „{ $what }“.
           *[anyone] Kein Fonso im Projekt „{ $project }“ darf Folgendes tun, egal an wen es geht: „{ $what }“.
        }
       *[fonso] { $to ->
            [address] { $fonso } darf Folgendes nicht tun, wenn es an { $address } geht: „{ $what }“.
            [domain] { $fonso } darf Folgendes nicht tun, wenn es an eine Adresse bei { $domain } geht: „{ $what }“.
           *[anyone] { $fonso } darf Folgendes nicht tun, egal an wen es geht: „{ $what }“.
        }
    }
   *[other] { $holder ->
        [every_fonso] { $to ->
            [address] Kein Fonso darf Folgendes mit „{ $subject }“ tun, wenn es an { $address } geht: „{ $what }“.
            [domain] Kein Fonso darf Folgendes mit „{ $subject }“ tun, wenn es an eine Adresse bei { $domain } geht: „{ $what }“.
           *[anyone] Kein Fonso darf Folgendes mit „{ $subject }“ tun, egal an wen es geht: „{ $what }“.
        }
        [project] { $to ->
            [address] Kein Fonso im Projekt „{ $project }“ darf Folgendes mit „{ $subject }“ tun, wenn es an { $address } geht: „{ $what }“.
            [domain] Kein Fonso im Projekt „{ $project }“ darf Folgendes mit „{ $subject }“ tun, wenn es an eine Adresse bei { $domain } geht: „{ $what }“.
           *[anyone] Kein Fonso im Projekt „{ $project }“ darf Folgendes mit „{ $subject }“ tun, egal an wen es geht: „{ $what }“.
        }
       *[fonso] { $to ->
            [address] { $fonso } darf Folgendes mit „{ $subject }“ nicht tun, wenn es an { $address } geht: „{ $what }“.
            [domain] { $fonso } darf Folgendes mit „{ $subject }“ nicht tun, wenn es an eine Adresse bei { $domain } geht: „{ $what }“.
           *[anyone] { $fonso } darf Folgendes mit „{ $subject }“ nicht tun, egal an wen es geht: „{ $what }“.
        }
    }
}

may_not_email = { $subject ->
    [missing] { $holder ->
        [every_fonso] { $to ->
            [address] Kein Fonso darf E-Mails an { $address } senden.
            [domain] Kein Fonso darf E-Mails an Adressen bei { $domain } senden.
           *[anyone] Kein Fonso darf E-Mails senden, egal an wen.
        }
        [project] { $to ->
            [address] Kein Fonso im Projekt „{ $project }“ darf E-Mails an { $address } senden.
            [domain] Kein Fonso im Projekt „{ $project }“ darf E-Mails an Adressen bei { $domain } senden.
           *[anyone] Kein Fonso im Projekt „{ $project }“ darf E-Mails senden, egal an wen.
        }
       *[fonso] { $to ->
            [address] { $fonso } darf keine E-Mails an { $address } senden.
            [domain] { $fonso } darf keine E-Mails an Adressen bei { $domain } senden.
           *[anyone] { $fonso } darf keine E-Mails senden, egal an wen.
        }
    }
   *[other] { $holder ->
        [every_fonso] { $to ->
            [address] Kein Fonso darf mit „{ $subject }“ E-Mails an { $address } senden.
            [domain] Kein Fonso darf mit „{ $subject }“ E-Mails an Adressen bei { $domain } senden.
           *[anyone] Kein Fonso darf mit „{ $subject }“ E-Mails senden, egal an wen.
        }
        [project] { $to ->
            [address] Kein Fonso im Projekt „{ $project }“ darf mit „{ $subject }“ E-Mails an { $address } senden.
            [domain] Kein Fonso im Projekt „{ $project }“ darf mit „{ $subject }“ E-Mails an Adressen bei { $domain } senden.
           *[anyone] Kein Fonso im Projekt „{ $project }“ darf mit „{ $subject }“ E-Mails senden, egal an wen.
        }
       *[fonso] { $to ->
            [address] { $fonso } darf mit „{ $subject }“ keine E-Mails an { $address } senden.
            [domain] { $fonso } darf mit „{ $subject }“ keine E-Mails an Adressen bei { $domain } senden.
           *[anyone] { $fonso } darf mit „{ $subject }“ keine E-Mails senden, egal an wen.
        }
    }
}

may_not_open = { $subject ->
    [missing] { $holder ->
        [every_fonso] { $site ->
            [host] Kein Fonso darf { $host } öffnen.
            [domain] Kein Fonso darf { $domain } oder eine Subdomain davon öffnen.
           *[public] Kein Fonso darf irgendeine öffentliche Website öffnen.
        }
        [project] { $site ->
            [host] Kein Fonso im Projekt „{ $project }“ darf { $host } öffnen.
            [domain] Kein Fonso im Projekt „{ $project }“ darf { $domain } oder eine Subdomain davon öffnen.
           *[public] Kein Fonso im Projekt „{ $project }“ darf irgendeine öffentliche Website öffnen.
        }
       *[fonso] { $site ->
            [host] { $fonso } darf { $host } nicht öffnen.
            [domain] { $fonso } darf { $domain } nicht öffnen, auch keine Subdomain davon.
           *[public] { $fonso } darf keine öffentliche Website öffnen.
        }
    }
   *[other] { $holder ->
        [every_fonso] { $site ->
            [host] Kein Fonso darf mit „{ $subject }“ { $host } öffnen.
            [domain] Kein Fonso darf mit „{ $subject }“ { $domain } oder eine Subdomain davon öffnen.
           *[public] Kein Fonso darf mit „{ $subject }“ irgendeine öffentliche Website öffnen.
        }
        [project] { $site ->
            [host] Kein Fonso im Projekt „{ $project }“ darf mit „{ $subject }“ { $host } öffnen.
            [domain] Kein Fonso im Projekt „{ $project }“ darf mit „{ $subject }“ { $domain } oder eine Subdomain davon öffnen.
           *[public] Kein Fonso im Projekt „{ $project }“ darf mit „{ $subject }“ irgendeine öffentliche Website öffnen.
        }
       *[fonso] { $site ->
            [host] { $fonso } darf mit „{ $subject }“ { $host } nicht öffnen.
            [domain] { $fonso } darf mit „{ $subject }“ { $domain } nicht öffnen, auch keine Subdomain davon.
           *[public] { $fonso } darf mit „{ $subject }“ keine öffentliche Website öffnen.
        }
    }
}

may_not_use = { $holder ->
    [every_fonso] Kein Fonso darf „{ $subject }“ verwenden.
    [project] Kein Fonso im Projekt „{ $project }“ darf „{ $subject }“ verwenden.
   *[fonso] { $fonso } darf „{ $subject }“ nicht verwenden.
}

may_not_use_on = { $holder ->
    [every_fonso] Kein Fonso darf „{ $subject }“ bei „{ $resource }“ verwenden.
    [project] Kein Fonso im Projekt „{ $project }“ darf „{ $subject }“ bei „{ $resource }“ verwenden.
   *[fonso] { $fonso } darf „{ $subject }“ bei „{ $resource }“ nicht verwenden.
}
