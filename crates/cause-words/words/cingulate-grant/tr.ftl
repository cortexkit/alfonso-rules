may_not_do = { $subject ->
    [missing] { $holder ->
        [every_fonso] Hiçbir Fonso şunu yapamaz: “{ $what }”.
        [project] “{ $project }” projesindeki hiçbir Fonso şunu yapamaz: “{ $what }”.
       *[fonso] { $fonso } şunu yapamaz: “{ $what }”.
    }
   *[other] { $holder ->
        [every_fonso] Hiçbir Fonso “{ $subject }” ile şunu yapamaz: “{ $what }”.
        [project] “{ $project }” projesindeki hiçbir Fonso “{ $subject }” ile şunu yapamaz: “{ $what }”.
       *[fonso] { $fonso } “{ $subject }” ile şunu yapamaz: “{ $what }”.
    }
}

may_not_do_at = { $subject ->
    [missing] { $holder ->
        [every_fonso] { $site ->
            [host] Hiçbir Fonso { $host } sitesinde şunu yapamaz: “{ $what }”.
            [domain] Hiçbir Fonso { $domain } sitesinde ve alt alan adlarında şunu yapamaz: “{ $what }”.
           *[public] Hiçbir Fonso herkese açık hiçbir web sitesinde şunu yapamaz: “{ $what }”.
        }
        [project] { $site ->
            [host] “{ $project }” projesindeki hiçbir Fonso { $host } sitesinde şunu yapamaz: “{ $what }”.
            [domain] “{ $project }” projesindeki hiçbir Fonso { $domain } sitesinde ve alt alan adlarında şunu yapamaz: “{ $what }”.
           *[public] “{ $project }” projesindeki hiçbir Fonso herkese açık hiçbir web sitesinde şunu yapamaz: “{ $what }”.
        }
       *[fonso] { $site ->
            [host] { $fonso } { $host } sitesinde şunu yapamaz: “{ $what }”.
            [domain] { $fonso } { $domain } sitesinde ve alt alan adlarında şunu yapamaz: “{ $what }”.
           *[public] { $fonso } herkese açık hiçbir web sitesinde şunu yapamaz: “{ $what }”.
        }
    }
   *[other] { $holder ->
        [every_fonso] { $site ->
            [host] Hiçbir Fonso { $host } sitesinde “{ $subject }” ile şunu yapamaz: “{ $what }”.
            [domain] Hiçbir Fonso { $domain } sitesinde ve alt alan adlarında “{ $subject }” ile şunu yapamaz: “{ $what }”.
           *[public] Hiçbir Fonso herkese açık hiçbir web sitesinde “{ $subject }” ile şunu yapamaz: “{ $what }”.
        }
        [project] { $site ->
            [host] “{ $project }” projesindeki hiçbir Fonso { $host } sitesinde “{ $subject }” ile şunu yapamaz: “{ $what }”.
            [domain] “{ $project }” projesindeki hiçbir Fonso { $domain } sitesinde ve alt alan adlarında “{ $subject }” ile şunu yapamaz: “{ $what }”.
           *[public] “{ $project }” projesindeki hiçbir Fonso herkese açık hiçbir web sitesinde “{ $subject }” ile şunu yapamaz: “{ $what }”.
        }
       *[fonso] { $site ->
            [host] { $fonso } { $host } sitesinde “{ $subject }” ile şunu yapamaz: “{ $what }”.
            [domain] { $fonso } { $domain } sitesinde ve alt alan adlarında “{ $subject }” ile şunu yapamaz: “{ $what }”.
           *[public] { $fonso } herkese açık hiçbir web sitesinde “{ $subject }” ile şunu yapamaz: “{ $what }”.
        }
    }
}

may_not_do_on = { $subject ->
    [missing] { $holder ->
        [every_fonso] Hiçbir Fonso “{ $resource }” üzerinde şunu yapamaz: “{ $what }”.
        [project] “{ $project }” projesindeki hiçbir Fonso “{ $resource }” üzerinde şunu yapamaz: “{ $what }”.
       *[fonso] { $fonso } “{ $resource }” üzerinde şunu yapamaz: “{ $what }”.
    }
   *[other] { $holder ->
        [every_fonso] Hiçbir Fonso “{ $resource }” üzerinde “{ $subject }” ile şunu yapamaz: “{ $what }”.
        [project] “{ $project }” projesindeki hiçbir Fonso “{ $resource }” üzerinde “{ $subject }” ile şunu yapamaz: “{ $what }”.
       *[fonso] { $fonso } “{ $resource }” üzerinde “{ $subject }” ile şunu yapamaz: “{ $what }”.
    }
}

may_not_do_to = { $subject ->
    [missing] { $holder ->
        [every_fonso] { $to ->
            [address] Hiçbir Fonso { $address } adresine yönelik olarak şunu yapamaz: “{ $what }”.
            [domain] Hiçbir Fonso { $domain } alan adındaki hiç kimseye yönelik olarak şunu yapamaz: “{ $what }”.
           *[anyone] Hiçbir Fonso hiç kimseye yönelik olarak şunu yapamaz: “{ $what }”.
        }
        [project] { $to ->
            [address] “{ $project }” projesindeki hiçbir Fonso { $address } adresine yönelik olarak şunu yapamaz: “{ $what }”.
            [domain] “{ $project }” projesindeki hiçbir Fonso { $domain } alan adındaki hiç kimseye yönelik olarak şunu yapamaz: “{ $what }”.
           *[anyone] “{ $project }” projesindeki hiçbir Fonso hiç kimseye yönelik olarak şunu yapamaz: “{ $what }”.
        }
       *[fonso] { $to ->
            [address] { $fonso } { $address } adresine yönelik olarak şunu yapamaz: “{ $what }”.
            [domain] { $fonso } { $domain } alan adındaki hiç kimseye yönelik olarak şunu yapamaz: “{ $what }”.
           *[anyone] { $fonso } hiç kimseye yönelik olarak şunu yapamaz: “{ $what }”.
        }
    }
   *[other] { $holder ->
        [every_fonso] { $to ->
            [address] Hiçbir Fonso { $address } adresine yönelik olarak “{ $subject }” ile şunu yapamaz: “{ $what }”.
            [domain] Hiçbir Fonso { $domain } alan adındaki hiç kimseye yönelik olarak “{ $subject }” ile şunu yapamaz: “{ $what }”.
           *[anyone] Hiçbir Fonso hiç kimseye yönelik olarak “{ $subject }” ile şunu yapamaz: “{ $what }”.
        }
        [project] { $to ->
            [address] “{ $project }” projesindeki hiçbir Fonso { $address } adresine yönelik olarak “{ $subject }” ile şunu yapamaz: “{ $what }”.
            [domain] “{ $project }” projesindeki hiçbir Fonso { $domain } alan adındaki hiç kimseye yönelik olarak “{ $subject }” ile şunu yapamaz: “{ $what }”.
           *[anyone] “{ $project }” projesindeki hiçbir Fonso hiç kimseye yönelik olarak “{ $subject }” ile şunu yapamaz: “{ $what }”.
        }
       *[fonso] { $to ->
            [address] { $fonso } { $address } adresine yönelik olarak “{ $subject }” ile şunu yapamaz: “{ $what }”.
            [domain] { $fonso } { $domain } alan adındaki hiç kimseye yönelik olarak “{ $subject }” ile şunu yapamaz: “{ $what }”.
           *[anyone] { $fonso } hiç kimseye yönelik olarak “{ $subject }” ile şunu yapamaz: “{ $what }”.
        }
    }
}

may_not_email = { $subject ->
    [missing] { $holder ->
        [every_fonso] { $to ->
            [address] Hiçbir Fonso { $address } adresine e-posta gönderemez.
            [domain] Hiçbir Fonso { $domain } alan adındaki hiç kimseye e-posta gönderemez.
           *[anyone] Hiçbir Fonso hiç kimseye e-posta gönderemez.
        }
        [project] { $to ->
            [address] “{ $project }” projesindeki hiçbir Fonso { $address } adresine e-posta gönderemez.
            [domain] “{ $project }” projesindeki hiçbir Fonso { $domain } alan adındaki hiç kimseye e-posta gönderemez.
           *[anyone] “{ $project }” projesindeki hiçbir Fonso hiç kimseye e-posta gönderemez.
        }
       *[fonso] { $to ->
            [address] { $fonso } { $address } adresine e-posta gönderemez.
            [domain] { $fonso } { $domain } alan adındaki hiç kimseye e-posta gönderemez.
           *[anyone] { $fonso } hiç kimseye e-posta gönderemez.
        }
    }
   *[other] { $holder ->
        [every_fonso] { $to ->
            [address] Hiçbir Fonso “{ $subject }” ile { $address } adresine e-posta gönderemez.
            [domain] Hiçbir Fonso “{ $subject }” ile { $domain } alan adındaki hiç kimseye e-posta gönderemez.
           *[anyone] Hiçbir Fonso “{ $subject }” ile hiç kimseye e-posta gönderemez.
        }
        [project] { $to ->
            [address] “{ $project }” projesindeki hiçbir Fonso “{ $subject }” ile { $address } adresine e-posta gönderemez.
            [domain] “{ $project }” projesindeki hiçbir Fonso “{ $subject }” ile { $domain } alan adındaki hiç kimseye e-posta gönderemez.
           *[anyone] “{ $project }” projesindeki hiçbir Fonso “{ $subject }” ile hiç kimseye e-posta gönderemez.
        }
       *[fonso] { $to ->
            [address] { $fonso } “{ $subject }” ile { $address } adresine e-posta gönderemez.
            [domain] { $fonso } “{ $subject }” ile { $domain } alan adındaki hiç kimseye e-posta gönderemez.
           *[anyone] { $fonso } “{ $subject }” ile hiç kimseye e-posta gönderemez.
        }
    }
}

may_not_open = { $subject ->
    [missing] { $holder ->
        [every_fonso] { $site ->
            [host] Hiçbir Fonso { $host } sitesini açamaz.
            [domain] Hiçbir Fonso { $domain } sitesini ve alt alan adlarını açamaz.
           *[public] Hiçbir Fonso herkese açık hiçbir web sitesini açamaz.
        }
        [project] { $site ->
            [host] “{ $project }” projesindeki hiçbir Fonso { $host } sitesini açamaz.
            [domain] “{ $project }” projesindeki hiçbir Fonso { $domain } sitesini ve alt alan adlarını açamaz.
           *[public] “{ $project }” projesindeki hiçbir Fonso herkese açık hiçbir web sitesini açamaz.
        }
       *[fonso] { $site ->
            [host] { $fonso } { $host } sitesini açamaz.
            [domain] { $fonso } { $domain } sitesini ve alt alan adlarını açamaz.
           *[public] { $fonso } herkese açık hiçbir web sitesini açamaz.
        }
    }
   *[other] { $holder ->
        [every_fonso] { $site ->
            [host] Hiçbir Fonso “{ $subject }” ile { $host } sitesini açamaz.
            [domain] Hiçbir Fonso “{ $subject }” ile { $domain } sitesini ve alt alan adlarını açamaz.
           *[public] Hiçbir Fonso “{ $subject }” ile herkese açık hiçbir web sitesini açamaz.
        }
        [project] { $site ->
            [host] “{ $project }” projesindeki hiçbir Fonso “{ $subject }” ile { $host } sitesini açamaz.
            [domain] “{ $project }” projesindeki hiçbir Fonso “{ $subject }” ile { $domain } sitesini ve alt alan adlarını açamaz.
           *[public] “{ $project }” projesindeki hiçbir Fonso “{ $subject }” ile herkese açık hiçbir web sitesini açamaz.
        }
       *[fonso] { $site ->
            [host] { $fonso } “{ $subject }” ile { $host } sitesini açamaz.
            [domain] { $fonso } “{ $subject }” ile { $domain } sitesini ve alt alan adlarını açamaz.
           *[public] { $fonso } “{ $subject }” ile herkese açık hiçbir web sitesini açamaz.
        }
    }
}

may_not_use = { $holder ->
    [every_fonso] Hiçbir Fonso “{ $subject }” öğesini kullanamaz.
    [project] “{ $project }” projesindeki hiçbir Fonso “{ $subject }” öğesini kullanamaz.
   *[fonso] { $fonso } “{ $subject }” öğesini kullanamaz.
}

may_not_use_on = { $holder ->
    [every_fonso] Hiçbir Fonso “{ $resource }” üzerinde “{ $subject }” öğesini kullanamaz.
    [project] “{ $project }” projesindeki hiçbir Fonso “{ $resource }” üzerinde “{ $subject }” öğesini kullanamaz.
   *[fonso] { $fonso } “{ $resource }” üzerinde “{ $subject }” öğesini kullanamaz.
}
