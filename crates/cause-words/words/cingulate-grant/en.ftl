# What a “Don’t allow” for all computers forbids: one line of it. `what` is an English verb with its object in every language, such as “send email”, because the
# signed text has no other. So the other languages say “this” and then what it is.

# A saved refusal forbids one action without naming a target. Use what as a verb, not a noun: it is the English verb with its object, if
# any, starting in lowercase (for example, 'send email'). subject is the name after 'with'; only the built-in browser is left unnamed. The
# holder is who is forbidden: every_fonso means no Fonso at all, project means no Fonso in the project (project is its name), and fonso
# means one Fonso (fonso has its ID and displayed name).
may_not_do = { $subject ->
    [missing] { $holder ->
        [every_fonso] No Fonso may { $what }.
        [project] No Fonso in { $project } may { $what }.
       *[fonso] { $fonso } may not { $what }.
    }
   *[other] { $holder ->
        [every_fonso] No Fonso may { $what } with { $subject }.
        [project] No Fonso in { $project } may { $what } with { $subject }.
       *[fonso] { $fonso } may not { $what } with { $subject }.
    }
}

# A saved refusal forbids one action on a website. Use what as a verb, not a noun: it is the English verb with its object, if any, starting
# in lowercase (for example, 'send email'). The English follows it with 'with' and the subject name if present (omitted only for the
# built-in browser), then the website. site is host for one host regardless of scheme or port (host), domain for it and everything below it
# (domain), or public for any public website (no host or domain value). The holder is who is forbidden: every_fonso means no Fonso at all,
# project means no Fonso in the project (project is its name), and fonso means one Fonso (fonso has its ID and displayed name).
may_not_do_at = { $subject ->
    [missing] { $holder ->
        [every_fonso] { $site ->
            [host] No Fonso may { $what } on { $host }.
            [domain] No Fonso may { $what } on { $domain } and everything below it.
           *[public] No Fonso may { $what } on any public website.
        }
        [project] { $site ->
            [host] No Fonso in { $project } may { $what } on { $host }.
            [domain] No Fonso in { $project } may { $what } on { $domain } and everything below it.
           *[public] No Fonso in { $project } may { $what } on any public website.
        }
       *[fonso] { $site ->
            [host] { $fonso } may not { $what } on { $host }.
            [domain] { $fonso } may not { $what } on { $domain } and everything below it.
           *[public] { $fonso } may not { $what } on any public website.
        }
    }
   *[other] { $holder ->
        [every_fonso] { $site ->
            [host] No Fonso may { $what } with { $subject } on { $host }.
            [domain] No Fonso may { $what } with { $subject } on { $domain } and everything below it.
           *[public] No Fonso may { $what } with { $subject } on any public website.
        }
        [project] { $site ->
            [host] No Fonso in { $project } may { $what } with { $subject } on { $host }.
            [domain] No Fonso in { $project } may { $what } with { $subject } on { $domain } and everything below it.
           *[public] No Fonso in { $project } may { $what } with { $subject } on any public website.
        }
       *[fonso] { $site ->
            [host] { $fonso } may not { $what } with { $subject } on { $host }.
            [domain] { $fonso } may not { $what } with { $subject } on { $domain } and everything below it.
           *[public] { $fonso } may not { $what } with { $subject } on any public website.
        }
    }
}

# A saved refusal forbids one action on a named resource other than an email destination or website. Use what as a verb, not a noun: it is
# the English verb with its object, if any, starting in lowercase (for example, 'send email'). subject is the name after 'with' (omitted
# only for the built-in browser), and resource is the target's display label. The holder is who is forbidden: every_fonso means no Fonso at
# all, project means no Fonso in the project (project is its name), and fonso means one Fonso (fonso has its ID and displayed name).
may_not_do_on = { $subject ->
    [missing] { $holder ->
        [every_fonso] No Fonso may { $what } on { $resource }.
        [project] No Fonso in { $project } may { $what } on { $resource }.
       *[fonso] { $fonso } may not { $what } on { $resource }.
    }
   *[other] { $holder ->
        [every_fonso] No Fonso may { $what } with { $subject } on { $resource }.
        [project] No Fonso in { $project } may { $what } with { $subject } on { $resource }.
       *[fonso] { $fonso } may not { $what } with { $subject } on { $resource }.
    }
}

# A saved refusal forbids one action directed to an email destination. Use what as a verb, not a noun: it is the English verb with its
# object, if any, starting in lowercase (for example, 'send email'). The English follows it with 'with' and the subject name if present
# (omitted only for the built-in browser), then the destination. to is address for one exact address (address), domain for anyone at that
# domain (domain), or anyone for any recipient (no address or domain value). The holder is who is forbidden: every_fonso means no Fonso at
# all, project means no Fonso in the project (project is its name), and fonso means one Fonso (fonso has its ID and displayed name).
may_not_do_to = { $subject ->
    [missing] { $holder ->
        [every_fonso] { $to ->
            [address] No Fonso may { $what } to { $address }.
            [domain] No Fonso may { $what } to anyone at { $domain }.
           *[anyone] No Fonso may { $what } to anyone.
        }
        [project] { $to ->
            [address] No Fonso in { $project } may { $what } to { $address }.
            [domain] No Fonso in { $project } may { $what } to anyone at { $domain }.
           *[anyone] No Fonso in { $project } may { $what } to anyone.
        }
       *[fonso] { $to ->
            [address] { $fonso } may not { $what } to { $address }.
            [domain] { $fonso } may not { $what } to anyone at { $domain }.
           *[anyone] { $fonso } may not { $what } to anyone.
        }
    }
   *[other] { $holder ->
        [every_fonso] { $to ->
            [address] No Fonso may { $what } with { $subject } to { $address }.
            [domain] No Fonso may { $what } with { $subject } to anyone at { $domain }.
           *[anyone] No Fonso may { $what } with { $subject } to anyone.
        }
        [project] { $to ->
            [address] No Fonso in { $project } may { $what } with { $subject } to { $address }.
            [domain] No Fonso in { $project } may { $what } with { $subject } to anyone at { $domain }.
           *[anyone] No Fonso in { $project } may { $what } with { $subject } to anyone.
        }
       *[fonso] { $to ->
            [address] { $fonso } may not { $what } with { $subject } to { $address }.
            [domain] { $fonso } may not { $what } with { $subject } to anyone at { $domain }.
           *[anyone] { $fonso } may not { $what } with { $subject } to anyone.
        }
    }
}

# A saved refusal forbids emailing a destination without naming a particular action. to is address for one exact address (address), domain
# for anyone at that domain (domain), or anyone for any recipient (no address or domain value). subject is the name after 'with' at the end,
# omitted only for the built-in browser. The holder is who is forbidden: every_fonso means no Fonso at all, project means no Fonso in the
# project (project is its name), and fonso means one Fonso (fonso has its ID and displayed name).
may_not_email = { $subject ->
    [missing] { $holder ->
        [every_fonso] { $to ->
            [address] No Fonso may email { $address }.
            [domain] No Fonso may email anyone at { $domain }.
           *[anyone] No Fonso may email anyone.
        }
        [project] { $to ->
            [address] No Fonso in { $project } may email { $address }.
            [domain] No Fonso in { $project } may email anyone at { $domain }.
           *[anyone] No Fonso in { $project } may email anyone.
        }
       *[fonso] { $to ->
            [address] { $fonso } may not email { $address }.
            [domain] { $fonso } may not email anyone at { $domain }.
           *[anyone] { $fonso } may not email anyone.
        }
    }
   *[other] { $holder ->
        [every_fonso] { $to ->
            [address] No Fonso may email { $address } with { $subject }.
            [domain] No Fonso may email anyone at { $domain } with { $subject }.
           *[anyone] No Fonso may email anyone with { $subject }.
        }
        [project] { $to ->
            [address] No Fonso in { $project } may email { $address } with { $subject }.
            [domain] No Fonso in { $project } may email anyone at { $domain } with { $subject }.
           *[anyone] No Fonso in { $project } may email anyone with { $subject }.
        }
       *[fonso] { $to ->
            [address] { $fonso } may not email { $address } with { $subject }.
            [domain] { $fonso } may not email anyone at { $domain } with { $subject }.
           *[anyone] { $fonso } may not email anyone with { $subject }.
        }
    }
}

# A saved refusal forbids opening a website without naming a particular action. site is host for one host regardless of scheme or port
# (host), domain for it and everything below it (domain), or public for any public website (no host or domain value). subject is the name
# after 'with' at the end, omitted only for the built-in browser. The holder is who is forbidden: every_fonso means no Fonso at all, project
# means no Fonso in the project (project is its name), and fonso means one Fonso (fonso has its ID and displayed name).
may_not_open = { $subject ->
    [missing] { $holder ->
        [every_fonso] { $site ->
            [host] No Fonso may open { $host }.
            [domain] No Fonso may open { $domain } and everything below it.
           *[public] No Fonso may open any public website.
        }
        [project] { $site ->
            [host] No Fonso in { $project } may open { $host }.
            [domain] No Fonso in { $project } may open { $domain } and everything below it.
           *[public] No Fonso in { $project } may open any public website.
        }
       *[fonso] { $site ->
            [host] { $fonso } may not open { $host }.
            [domain] { $fonso } may not open { $domain } and everything below it.
           *[public] { $fonso } may not open any public website.
        }
    }
   *[other] { $holder ->
        [every_fonso] { $site ->
            [host] No Fonso may open { $host } with { $subject }.
            [domain] No Fonso may open { $domain } and everything below it with { $subject }.
           *[public] No Fonso may open any public website with { $subject }.
        }
        [project] { $site ->
            [host] No Fonso in { $project } may open { $host } with { $subject }.
            [domain] No Fonso in { $project } may open { $domain } and everything below it with { $subject }.
           *[public] No Fonso in { $project } may open any public website with { $subject }.
        }
       *[fonso] { $site ->
            [host] { $fonso } may not open { $host } with { $subject }.
            [domain] { $fonso } may not open { $domain } and everything below it with { $subject }.
           *[public] { $fonso } may not open any public website with { $subject }.
        }
    }
}

# A saved refusal forbids using something at all, with no particular action or target. subject is the name of what must not be used,
# including the built-in browser when it is the subject. The holder is who is forbidden: every_fonso means no Fonso at all, project means no
# Fonso in the project (project is its name), and fonso means one Fonso (fonso has its ID and displayed name).
may_not_use = { $holder ->
    [every_fonso] No Fonso may use { $subject }.
    [project] No Fonso in { $project } may use { $subject }.
   *[fonso] { $fonso } may not use { $subject }.
}

# A saved refusal forbids using something on a named resource other than an email destination or website, with no particular action. subject
# is the name of what must not be used, including the built-in browser when it is the subject, and resource is the target's display label.
# The holder is who is forbidden: every_fonso means no Fonso at all, project means no Fonso in the project (project is its name), and fonso
# means one Fonso (fonso has its ID and displayed name).
may_not_use_on = { $holder ->
    [every_fonso] No Fonso may use { $subject } on { $resource }.
    [project] No Fonso in { $project } may use { $subject } on { $resource }.
   *[fonso] { $fonso } may not use { $subject } on { $resource }.
}
