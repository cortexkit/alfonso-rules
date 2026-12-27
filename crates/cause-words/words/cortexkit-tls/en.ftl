# Secure connections and proxies, the same for every part of CortexKit.
# $host is an address such as api.example.com: of the server in certificate_… and no_secure_connection, of the proxy itself in proxy_….

# Often the computer's own clock is wrong.
certificate_expired = { $host ->
        [missing] The certificate of a server has expired or isn’t valid yet.
       *[other] The certificate of { $host } has expired or isn’t valid yet.
    }
    .help = { $computer ->
        [here] Check that the date and the time of this computer are right. If they are, whoever runs the server has to replace the certificate.
        [unnamed] Check that the date and the time of that computer are right. If they are, whoever runs the server has to replace the certificate.
       *[other] Check that the date and the time of { $computer } are right. If they are, whoever runs the server has to replace the certificate.
    }
# Company networks and some antivirus programs look into connections and use a certificate of their own for it.
certificate_not_trusted = { $host ->
        [missing] The certificate of a server isn’t trusted, so there’s no connection.
       *[other] The certificate of { $host } isn’t trusted, so there’s no connection.
    }
    .help = { $computer ->
        [here] If your network or an antivirus program looks into connections, this computer has to trust its certificate, too. Whoever runs your network can set that up.
        [unnamed] If your network or an antivirus program looks into connections, that computer has to trust its certificate, too. Whoever runs your network can set that up.
       *[other] If your network or an antivirus program looks into connections, { $computer } has to trust its certificate, too. Whoever runs your network can set that up.
    }
certificate_wrong_address = { $host ->
        [missing] The certificate of a server is for another address.
       *[other] The certificate of { $host } is for another address.
    }
    .help = Check the address. If it’s right, whoever runs the server has to correct the certificate.
no_secure_connection = { $host ->
        [missing] A secure connection couldn’t be made.
       *[other] A secure connection to { $host } couldn’t be made.
    }
    .help = Check the internet connection, then try again.
# The network of a company often lets programs reach the internet only through a proxy. Either it got no name and password, or it doesn't accept them.
proxy_needs_sign_in = { $host ->
        [missing] Your network’s proxy wants a sign-in, so there’s no connection.
       *[other] The proxy { $host } wants a sign-in, so there’s no connection.
    }
    .help = Check the name and the password in the proxy settings, or ask whoever runs your network.
proxy_not_usable = { $host ->
        [missing] { -cortexkit } can’t use the proxy setting that’s saved.
       *[other] { -cortexkit } can’t use the setting that’s saved for the proxy { $host }.
    }
    .help = Check the proxy settings, or ask whoever runs your network.
proxy_refused = { $host ->
        [missing] Your network’s proxy doesn’t let this connection through.
       *[other] The proxy { $host } doesn’t let this connection through.
    }
    .help = Ask whoever runs your network to allow it.
proxy_unreachable = { $host ->
        [missing] Your network’s proxy doesn’t answer, so there’s no connection.
       *[other] The proxy { $host } doesn’t answer, so there’s no connection.
    }
    .help = Check its address in the proxy settings, or ask whoever runs your network.
