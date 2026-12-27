may_not_do = { $subject ->
    [missing] { $holder ->
        [every_fonso] Ningún Fonso puede hacer esto: «{ $what }».
        [project] Ningún Fonso del proyecto «{ $project }» puede hacer esto: «{ $what }».
       *[fonso] { $fonso } no puede hacer esto: «{ $what }».
    }
   *[other] { $holder ->
        [every_fonso] Ningún Fonso puede hacer esto con «{ $subject }»: «{ $what }».
        [project] Ningún Fonso del proyecto «{ $project }» puede hacer esto con «{ $subject }»: «{ $what }».
       *[fonso] { $fonso } no puede hacer esto con «{ $subject }»: «{ $what }».
    }
}

may_not_do_at = { $subject ->
    [missing] { $holder ->
        [every_fonso] { $site ->
            [host] Ningún Fonso puede hacer esto en { $host }: «{ $what }».
            [domain] Ningún Fonso puede hacer esto en { $domain } ni en ninguno de sus subdominios: «{ $what }».
           *[public] Ningún Fonso puede hacer esto en ningún sitio web público: «{ $what }».
        }
        [project] { $site ->
            [host] Ningún Fonso del proyecto «{ $project }» puede hacer esto en { $host }: «{ $what }».
            [domain] Ningún Fonso del proyecto «{ $project }» puede hacer esto en { $domain } ni en ninguno de sus subdominios: «{ $what }».
           *[public] Ningún Fonso del proyecto «{ $project }» puede hacer esto en ningún sitio web público: «{ $what }».
        }
       *[fonso] { $site ->
            [host] { $fonso } no puede hacer esto en { $host }: «{ $what }».
            [domain] { $fonso } no puede hacer esto en { $domain } ni en ninguno de sus subdominios: «{ $what }».
           *[public] { $fonso } no puede hacer esto en ningún sitio web público: «{ $what }».
        }
    }
   *[other] { $holder ->
        [every_fonso] { $site ->
            [host] Ningún Fonso puede hacer esto con «{ $subject }» en { $host }: «{ $what }».
            [domain] Ningún Fonso puede hacer esto con «{ $subject }» en { $domain } ni en ninguno de sus subdominios: «{ $what }».
           *[public] Ningún Fonso puede hacer esto con «{ $subject }» en ningún sitio web público: «{ $what }».
        }
        [project] { $site ->
            [host] Ningún Fonso del proyecto «{ $project }» puede hacer esto con «{ $subject }» en { $host }: «{ $what }».
            [domain] Ningún Fonso del proyecto «{ $project }» puede hacer esto con «{ $subject }» en { $domain } ni en ninguno de sus subdominios: «{ $what }».
           *[public] Ningún Fonso del proyecto «{ $project }» puede hacer esto con «{ $subject }» en ningún sitio web público: «{ $what }».
        }
       *[fonso] { $site ->
            [host] { $fonso } no puede hacer esto con «{ $subject }» en { $host }: «{ $what }».
            [domain] { $fonso } no puede hacer esto con «{ $subject }» en { $domain } ni en ninguno de sus subdominios: «{ $what }».
           *[public] { $fonso } no puede hacer esto con «{ $subject }» en ningún sitio web público: «{ $what }».
        }
    }
}

may_not_do_on = { $subject ->
    [missing] { $holder ->
        [every_fonso] Ningún Fonso puede hacer esto en «{ $resource }»: «{ $what }».
        [project] Ningún Fonso del proyecto «{ $project }» puede hacer esto en «{ $resource }»: «{ $what }».
       *[fonso] { $fonso } no puede hacer esto en «{ $resource }»: «{ $what }».
    }
   *[other] { $holder ->
        [every_fonso] Ningún Fonso puede hacer esto con «{ $subject }» en «{ $resource }»: «{ $what }».
        [project] Ningún Fonso del proyecto «{ $project }» puede hacer esto con «{ $subject }» en «{ $resource }»: «{ $what }».
       *[fonso] { $fonso } no puede hacer esto con «{ $subject }» en «{ $resource }»: «{ $what }».
    }
}

may_not_do_to = { $subject ->
    [missing] { $holder ->
        [every_fonso] { $to ->
            [address] Ningún Fonso puede hacer esto si va dirigido a { $address }: «{ $what }».
            [domain] Ningún Fonso puede hacer esto si va dirigido a alguien de { $domain }: «{ $what }».
           *[anyone] Ningún Fonso puede hacer esto, sea quien sea el destinatario: «{ $what }».
        }
        [project] { $to ->
            [address] Ningún Fonso del proyecto «{ $project }» puede hacer esto si va dirigido a { $address }: «{ $what }».
            [domain] Ningún Fonso del proyecto «{ $project }» puede hacer esto si va dirigido a alguien de { $domain }: «{ $what }».
           *[anyone] Ningún Fonso del proyecto «{ $project }» puede hacer esto, sea quien sea el destinatario: «{ $what }».
        }
       *[fonso] { $to ->
            [address] { $fonso } no puede hacer esto si va dirigido a { $address }: «{ $what }».
            [domain] { $fonso } no puede hacer esto si va dirigido a alguien de { $domain }: «{ $what }».
           *[anyone] { $fonso } no puede hacer esto, sea quien sea el destinatario: «{ $what }».
        }
    }
   *[other] { $holder ->
        [every_fonso] { $to ->
            [address] Ningún Fonso puede hacer esto con «{ $subject }» si va dirigido a { $address }: «{ $what }».
            [domain] Ningún Fonso puede hacer esto con «{ $subject }» si va dirigido a alguien de { $domain }: «{ $what }».
           *[anyone] Ningún Fonso puede hacer esto con «{ $subject }», sea quien sea el destinatario: «{ $what }».
        }
        [project] { $to ->
            [address] Ningún Fonso del proyecto «{ $project }» puede hacer esto con «{ $subject }» si va dirigido a { $address }: «{ $what }».
            [domain] Ningún Fonso del proyecto «{ $project }» puede hacer esto con «{ $subject }» si va dirigido a alguien de { $domain }: «{ $what }».
           *[anyone] Ningún Fonso del proyecto «{ $project }» puede hacer esto con «{ $subject }», sea quien sea el destinatario: «{ $what }».
        }
       *[fonso] { $to ->
            [address] { $fonso } no puede hacer esto con «{ $subject }» si va dirigido a { $address }: «{ $what }».
            [domain] { $fonso } no puede hacer esto con «{ $subject }» si va dirigido a alguien de { $domain }: «{ $what }».
           *[anyone] { $fonso } no puede hacer esto con «{ $subject }», sea quien sea el destinatario: «{ $what }».
        }
    }
}

may_not_email = { $subject ->
    [missing] { $holder ->
        [every_fonso] { $to ->
            [address] Ningún Fonso puede enviar correos a { $address }.
            [domain] Ningún Fonso puede enviar correos a nadie de { $domain }.
           *[anyone] Ningún Fonso puede enviar correos a nadie.
        }
        [project] { $to ->
            [address] Ningún Fonso del proyecto «{ $project }» puede enviar correos a { $address }.
            [domain] Ningún Fonso del proyecto «{ $project }» puede enviar correos a nadie de { $domain }.
           *[anyone] Ningún Fonso del proyecto «{ $project }» puede enviar correos a nadie.
        }
       *[fonso] { $to ->
            [address] { $fonso } no puede enviar correos a { $address }.
            [domain] { $fonso } no puede enviar correos a nadie de { $domain }.
           *[anyone] { $fonso } no puede enviar correos a nadie.
        }
    }
   *[other] { $holder ->
        [every_fonso] { $to ->
            [address] Ningún Fonso puede enviar correos con «{ $subject }» a { $address }.
            [domain] Ningún Fonso puede enviar correos con «{ $subject }» a nadie de { $domain }.
           *[anyone] Ningún Fonso puede enviar correos con «{ $subject }» a nadie.
        }
        [project] { $to ->
            [address] Ningún Fonso del proyecto «{ $project }» puede enviar correos con «{ $subject }» a { $address }.
            [domain] Ningún Fonso del proyecto «{ $project }» puede enviar correos con «{ $subject }» a nadie de { $domain }.
           *[anyone] Ningún Fonso del proyecto «{ $project }» puede enviar correos con «{ $subject }» a nadie.
        }
       *[fonso] { $to ->
            [address] { $fonso } no puede enviar correos con «{ $subject }» a { $address }.
            [domain] { $fonso } no puede enviar correos con «{ $subject }» a nadie de { $domain }.
           *[anyone] { $fonso } no puede enviar correos con «{ $subject }» a nadie.
        }
    }
}

may_not_open = { $subject ->
    [missing] { $holder ->
        [every_fonso] { $site ->
            [host] Ningún Fonso puede abrir { $host }.
            [domain] Ningún Fonso puede abrir { $domain } ni ninguno de sus subdominios.
           *[public] Ningún Fonso puede abrir ningún sitio web público.
        }
        [project] { $site ->
            [host] Ningún Fonso del proyecto «{ $project }» puede abrir { $host }.
            [domain] Ningún Fonso del proyecto «{ $project }» puede abrir { $domain } ni ninguno de sus subdominios.
           *[public] Ningún Fonso del proyecto «{ $project }» puede abrir ningún sitio web público.
        }
       *[fonso] { $site ->
            [host] { $fonso } no puede abrir { $host }.
            [domain] { $fonso } no puede abrir { $domain } ni ninguno de sus subdominios.
           *[public] { $fonso } no puede abrir ningún sitio web público.
        }
    }
   *[other] { $holder ->
        [every_fonso] { $site ->
            [host] Ningún Fonso puede abrir { $host } con «{ $subject }».
            [domain] Ningún Fonso puede abrir { $domain } ni ninguno de sus subdominios con «{ $subject }».
           *[public] Ningún Fonso puede abrir ningún sitio web público con «{ $subject }».
        }
        [project] { $site ->
            [host] Ningún Fonso del proyecto «{ $project }» puede abrir { $host } con «{ $subject }».
            [domain] Ningún Fonso del proyecto «{ $project }» puede abrir { $domain } ni ninguno de sus subdominios con «{ $subject }».
           *[public] Ningún Fonso del proyecto «{ $project }» puede abrir ningún sitio web público con «{ $subject }».
        }
       *[fonso] { $site ->
            [host] { $fonso } no puede abrir { $host } con «{ $subject }».
            [domain] { $fonso } no puede abrir { $domain } ni ninguno de sus subdominios con «{ $subject }».
           *[public] { $fonso } no puede abrir ningún sitio web público con «{ $subject }».
        }
    }
}

may_not_use = { $holder ->
    [every_fonso] Ningún Fonso puede usar «{ $subject }».
    [project] Ningún Fonso del proyecto «{ $project }» puede usar «{ $subject }».
   *[fonso] { $fonso } no puede usar «{ $subject }».
}

may_not_use_on = { $holder ->
    [every_fonso] Ningún Fonso puede usar «{ $subject }» en «{ $resource }».
    [project] Ningún Fonso del proyecto «{ $project }» puede usar «{ $subject }» en «{ $resource }».
   *[fonso] { $fonso } no puede usar «{ $subject }» en «{ $resource }».
}
