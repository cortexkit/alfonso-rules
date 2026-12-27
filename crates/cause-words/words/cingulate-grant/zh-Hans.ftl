may_not_do = { $subject ->
    [missing] { $holder ->
        [every_fonso] 任何 Fonso 都不能执行以下操作：“{ $what }”。
        [project] 项目“{ $project }”中的任何 Fonso 都不能执行以下操作：“{ $what }”。
       *[fonso] { $fonso } 不能执行以下操作：“{ $what }”。
    }
   *[other] { $holder ->
        [every_fonso] 任何 Fonso 都不能使用“{ $subject }”执行以下操作：“{ $what }”。
        [project] 项目“{ $project }”中的任何 Fonso 都不能使用“{ $subject }”执行以下操作：“{ $what }”。
       *[fonso] { $fonso } 不能使用“{ $subject }”执行以下操作：“{ $what }”。
    }
}

may_not_do_at = { $subject ->
    [missing] { $holder ->
        [every_fonso] { $site ->
            [host] 任何 Fonso 都不能在 { $host } 上执行以下操作：“{ $what }”。
            [domain] 任何 Fonso 都不能在 { $domain } 及其所有子域名上执行以下操作：“{ $what }”。
           *[public] 任何 Fonso 都不能在任何公开网站上执行以下操作：“{ $what }”。
        }
        [project] { $site ->
            [host] 项目“{ $project }”中的任何 Fonso 都不能在 { $host } 上执行以下操作：“{ $what }”。
            [domain] 项目“{ $project }”中的任何 Fonso 都不能在 { $domain } 及其所有子域名上执行以下操作：“{ $what }”。
           *[public] 项目“{ $project }”中的任何 Fonso 都不能在任何公开网站上执行以下操作：“{ $what }”。
        }
       *[fonso] { $site ->
            [host] { $fonso } 不能在 { $host } 上执行以下操作：“{ $what }”。
            [domain] { $fonso } 不能在 { $domain } 及其所有子域名上执行以下操作：“{ $what }”。
           *[public] { $fonso } 不能在任何公开网站上执行以下操作：“{ $what }”。
        }
    }
   *[other] { $holder ->
        [every_fonso] { $site ->
            [host] 任何 Fonso 都不能在 { $host } 上使用“{ $subject }”执行以下操作：“{ $what }”。
            [domain] 任何 Fonso 都不能在 { $domain } 及其所有子域名上使用“{ $subject }”执行以下操作：“{ $what }”。
           *[public] 任何 Fonso 都不能在任何公开网站上使用“{ $subject }”执行以下操作：“{ $what }”。
        }
        [project] { $site ->
            [host] 项目“{ $project }”中的任何 Fonso 都不能在 { $host } 上使用“{ $subject }”执行以下操作：“{ $what }”。
            [domain] 项目“{ $project }”中的任何 Fonso 都不能在 { $domain } 及其所有子域名上使用“{ $subject }”执行以下操作：“{ $what }”。
           *[public] 项目“{ $project }”中的任何 Fonso 都不能在任何公开网站上使用“{ $subject }”执行以下操作：“{ $what }”。
        }
       *[fonso] { $site ->
            [host] { $fonso } 不能在 { $host } 上使用“{ $subject }”执行以下操作：“{ $what }”。
            [domain] { $fonso } 不能在 { $domain } 及其所有子域名上使用“{ $subject }”执行以下操作：“{ $what }”。
           *[public] { $fonso } 不能在任何公开网站上使用“{ $subject }”执行以下操作：“{ $what }”。
        }
    }
}

may_not_do_on = { $subject ->
    [missing] { $holder ->
        [every_fonso] 任何 Fonso 都不能在“{ $resource }”上执行以下操作：“{ $what }”。
        [project] 项目“{ $project }”中的任何 Fonso 都不能在“{ $resource }”上执行以下操作：“{ $what }”。
       *[fonso] { $fonso } 不能在“{ $resource }”上执行以下操作：“{ $what }”。
    }
   *[other] { $holder ->
        [every_fonso] 任何 Fonso 都不能在“{ $resource }”上使用“{ $subject }”执行以下操作：“{ $what }”。
        [project] 项目“{ $project }”中的任何 Fonso 都不能在“{ $resource }”上使用“{ $subject }”执行以下操作：“{ $what }”。
       *[fonso] { $fonso } 不能在“{ $resource }”上使用“{ $subject }”执行以下操作：“{ $what }”。
    }
}

may_not_do_to = { $subject ->
    [missing] { $holder ->
        [every_fonso] { $to ->
            [address] 任何 Fonso 都不能向 { $address } 执行以下操作：“{ $what }”。
            [domain] 任何 Fonso 都不能向 { $domain } 的任何人执行以下操作：“{ $what }”。
           *[anyone] 任何 Fonso 都不能向任何人执行以下操作：“{ $what }”。
        }
        [project] { $to ->
            [address] 项目“{ $project }”中的任何 Fonso 都不能向 { $address } 执行以下操作：“{ $what }”。
            [domain] 项目“{ $project }”中的任何 Fonso 都不能向 { $domain } 的任何人执行以下操作：“{ $what }”。
           *[anyone] 项目“{ $project }”中的任何 Fonso 都不能向任何人执行以下操作：“{ $what }”。
        }
       *[fonso] { $to ->
            [address] { $fonso } 不能向 { $address } 执行以下操作：“{ $what }”。
            [domain] { $fonso } 不能向 { $domain } 的任何人执行以下操作：“{ $what }”。
           *[anyone] { $fonso } 不能向任何人执行以下操作：“{ $what }”。
        }
    }
   *[other] { $holder ->
        [every_fonso] { $to ->
            [address] 任何 Fonso 都不能向 { $address } 使用“{ $subject }”执行以下操作：“{ $what }”。
            [domain] 任何 Fonso 都不能向 { $domain } 的任何人使用“{ $subject }”执行以下操作：“{ $what }”。
           *[anyone] 任何 Fonso 都不能向任何人使用“{ $subject }”执行以下操作：“{ $what }”。
        }
        [project] { $to ->
            [address] 项目“{ $project }”中的任何 Fonso 都不能向 { $address } 使用“{ $subject }”执行以下操作：“{ $what }”。
            [domain] 项目“{ $project }”中的任何 Fonso 都不能向 { $domain } 的任何人使用“{ $subject }”执行以下操作：“{ $what }”。
           *[anyone] 项目“{ $project }”中的任何 Fonso 都不能向任何人使用“{ $subject }”执行以下操作：“{ $what }”。
        }
       *[fonso] { $to ->
            [address] { $fonso } 不能向 { $address } 使用“{ $subject }”执行以下操作：“{ $what }”。
            [domain] { $fonso } 不能向 { $domain } 的任何人使用“{ $subject }”执行以下操作：“{ $what }”。
           *[anyone] { $fonso } 不能向任何人使用“{ $subject }”执行以下操作：“{ $what }”。
        }
    }
}

may_not_email = { $subject ->
    [missing] { $holder ->
        [every_fonso] { $to ->
            [address] 任何 Fonso 都不能向 { $address } 发送邮件。
            [domain] 任何 Fonso 都不能向 { $domain } 的任何人发送邮件。
           *[anyone] 任何 Fonso 都不能向任何人发送邮件。
        }
        [project] { $to ->
            [address] 项目“{ $project }”中的任何 Fonso 都不能向 { $address } 发送邮件。
            [domain] 项目“{ $project }”中的任何 Fonso 都不能向 { $domain } 的任何人发送邮件。
           *[anyone] 项目“{ $project }”中的任何 Fonso 都不能向任何人发送邮件。
        }
       *[fonso] { $to ->
            [address] { $fonso } 不能向 { $address } 发送邮件。
            [domain] { $fonso } 不能向 { $domain } 的任何人发送邮件。
           *[anyone] { $fonso } 不能向任何人发送邮件。
        }
    }
   *[other] { $holder ->
        [every_fonso] { $to ->
            [address] 任何 Fonso 都不能使用“{ $subject }”向 { $address } 发送邮件。
            [domain] 任何 Fonso 都不能使用“{ $subject }”向 { $domain } 的任何人发送邮件。
           *[anyone] 任何 Fonso 都不能使用“{ $subject }”向任何人发送邮件。
        }
        [project] { $to ->
            [address] 项目“{ $project }”中的任何 Fonso 都不能使用“{ $subject }”向 { $address } 发送邮件。
            [domain] 项目“{ $project }”中的任何 Fonso 都不能使用“{ $subject }”向 { $domain } 的任何人发送邮件。
           *[anyone] 项目“{ $project }”中的任何 Fonso 都不能使用“{ $subject }”向任何人发送邮件。
        }
       *[fonso] { $to ->
            [address] { $fonso } 不能使用“{ $subject }”向 { $address } 发送邮件。
            [domain] { $fonso } 不能使用“{ $subject }”向 { $domain } 的任何人发送邮件。
           *[anyone] { $fonso } 不能使用“{ $subject }”向任何人发送邮件。
        }
    }
}

may_not_open = { $subject ->
    [missing] { $holder ->
        [every_fonso] { $site ->
            [host] 任何 Fonso 都不能打开 { $host }。
            [domain] 任何 Fonso 都不能打开 { $domain } 及其所有子域名。
           *[public] 任何 Fonso 都不能打开任何公开网站。
        }
        [project] { $site ->
            [host] 项目“{ $project }”中的任何 Fonso 都不能打开 { $host }。
            [domain] 项目“{ $project }”中的任何 Fonso 都不能打开 { $domain } 及其所有子域名。
           *[public] 项目“{ $project }”中的任何 Fonso 都不能打开任何公开网站。
        }
       *[fonso] { $site ->
            [host] { $fonso } 不能打开 { $host }。
            [domain] { $fonso } 不能打开 { $domain } 及其所有子域名。
           *[public] { $fonso } 不能打开任何公开网站。
        }
    }
   *[other] { $holder ->
        [every_fonso] { $site ->
            [host] 任何 Fonso 都不能使用“{ $subject }”打开 { $host }。
            [domain] 任何 Fonso 都不能使用“{ $subject }”打开 { $domain } 及其所有子域名。
           *[public] 任何 Fonso 都不能使用“{ $subject }”打开任何公开网站。
        }
        [project] { $site ->
            [host] 项目“{ $project }”中的任何 Fonso 都不能使用“{ $subject }”打开 { $host }。
            [domain] 项目“{ $project }”中的任何 Fonso 都不能使用“{ $subject }”打开 { $domain } 及其所有子域名。
           *[public] 项目“{ $project }”中的任何 Fonso 都不能使用“{ $subject }”打开任何公开网站。
        }
       *[fonso] { $site ->
            [host] { $fonso } 不能使用“{ $subject }”打开 { $host }。
            [domain] { $fonso } 不能使用“{ $subject }”打开 { $domain } 及其所有子域名。
           *[public] { $fonso } 不能使用“{ $subject }”打开任何公开网站。
        }
    }
}

may_not_use = { $holder ->
    [every_fonso] 任何 Fonso 都不能使用“{ $subject }”。
    [project] 项目“{ $project }”中的任何 Fonso 都不能使用“{ $subject }”。
   *[fonso] { $fonso } 不能使用“{ $subject }”。
}

may_not_use_on = { $holder ->
    [every_fonso] 任何 Fonso 都不能在“{ $resource }”上使用“{ $subject }”。
    [project] 项目“{ $project }”中的任何 Fonso 都不能在“{ $resource }”上使用“{ $subject }”。
   *[fonso] { $fonso } 不能在“{ $resource }”上使用“{ $subject }”。
}
