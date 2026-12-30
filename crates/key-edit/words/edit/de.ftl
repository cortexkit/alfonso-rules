# Labels on the saved key card and its edit page. “Replace” changes only the value, not the websites.
# The page also serves the saved login of a website: a user name with its password. [login] is for that, [key] for an API key.
# What is replaced there is the password. The whole saved thing is the login.
edit = Bearbeiten…
websites = Websites
key = { $kind ->
        [login] Passwort
       *[key] Schlüssel
    }
add = Website hinzufügen…
remove = Entfernen
cancel = Abbrechen
save_websites = Websites speichern
replace = Ersetzen…
replace_key = { $kind ->
        [login] Passwort ersetzen
       *[key] Schlüssel ersetzen
    }
saved = Gespeichert
never_shown = Der Schlüssel wird nie angezeigt.
# The same two beside the heading of a login’s password. They have lines of their own because some languages need other words there.
saved_password = Gespeichert
password_never_shown = Das Passwort wird nie angezeigt.
current_websites = Aktuell gespeicherte Websites
# These titles may name the saved key. $name is a name chosen by the person, not a website or a value.
edit_named = { $name } bearbeiten
edit_unnamed = { $kind ->
        [login] Login bearbeiten
       *[key] Schlüssel bearbeiten
    }
new_key = Neuer Schlüssel
new_password = Neues Passwort
new_key_for = Neuer Schlüssel für { $name }
new_password_for = Neues Passwort für { $name }
# The new value replaces the old one; $name is the computer's display name, supplied by the app.
goes_everywhere = Ersetzt den alten Wert auf all deinen Computern.
goes_here = Ersetzt den alten Wert auf dem Computer.
goes_named = Ersetzt den alten Wert auf { $name }.
# Websites added or removed by the current draft. A Fonso is a person, not software referred to as “it”.
sites_added = { $kind ->
        [login] Fonsos fragen nach, bevor sie den Login auf einer neuen Website verwenden.
       *[key] Fonsos fragen nach, bevor sie den Schlüssel auf einer neuen Website verwenden.
    }
sites_removed = { $kind ->
        [login] Fonsos können den Login auf den Websites, die du entfernt hast, nicht mehr verwenden.
       *[key] Fonsos können den Schlüssel auf den Websites, die du entfernt hast, nicht mehr verwenden.
    }
sites_removed_shared = { $kind ->
        [login] Fonsos können den Login auf den Websites, die du entfernt hast, nicht mehr verwenden. Das gilt auch auf deinen anderen Computern, sobald die Änderung dort ankommt.
       *[key] Fonsos können den Schlüssel auf den Websites, die du entfernt hast, nicht mehr verwenden. Das gilt auch auf deinen anderen Computern, sobald die Änderung dort ankommt.
    }
question_too_long = Füge weniger Websites auf einmal hinzu.
# Field errors, shown right under the address or value the person entered.
website_empty = Gib eine Website ein.
address_space = Entferne Leerzeichen und Zeilenumbrüche aus der Adresse.
address_https = Verwende eine HTTPS-Adresse.
address_user = Lass den Benutzernamen in der Adresse weg.
address_question = Entferne das Fragezeichen und alles danach.
address_fragment = Entferne das Zeichen # und alles danach.
address_form = Prüfe die Website-Adresse.
address_long = Diese Adresse ist zu lang.
address_star = Prüfe, wo du das Sternchen gesetzt hast.
address_public = Ein Sternchen darf keine Websites einschließen, die jeder registrieren kann.
address_port = Prüfe die Portnummer.
address_login_port = Lass den Port in der Adresse für diese Anmeldung weg.
address_use_name = Verwende den Namen der Website statt ihrer IP-Adresse.
address_number = Prüfe die IP-Adresse.
address_number_refused = Diese IP-Adresse kann nicht verwendet werden.
address_twice = Diese Website steht schon in der Liste.
value_long = Der neue Wert ist zu lang.
password_unsendable = Das Passwort enthält ein Zeichen, das nicht gesendet werden kann.
# The old copy on another computer. $computer, $first and $second name computers, or stand for an unnamed computer.
another_computer = ein anderer Computer
another_computer_start = Ein anderer Computer
awaits = Wird geändert… Warte auf { $computer }.
behind_one = { $computer } hat noch den alten Wert.
behind_two = { $first } und { $second } haben noch den alten Wert.
behind_many = { NUMBER($count) } Computer haben noch den alten Wert.
# The permission no longer covers everything this key can do. $sites is a list of addresses.
only_on = Nur auf { $sites }
no_coverage = Auf keiner Website mehr
# A missing answer is not proof of failure or success. A changed notice is only for a known change.
changed = { $kind ->
        [login] Dieser Login wurde geändert. Prüfe ihn vor dem Speichern.
       *[key] Dieser Schlüssel wurde geändert. Prüfe ihn vor dem Speichern.
    }
websites_stay = Deine Änderungen stehen noch in den Feldern für die Websites.
value_stays = Der neue Wert steht noch im Feld.
missing = { $kind ->
        [login] Diesen Login gibt es nicht mehr.
       *[key] Diesen Schlüssel gibt es nicht mehr.
    }
not_reached = Die Anfrage hat den Tresor nicht erreicht.
unclear = Es ist nicht klar, ob die Änderung gespeichert wurde. Sieh nach, bevor du es noch einmal versuchst.
left_unclear = Es ist nicht klar, ob die Änderung gespeichert wurde, bevor du die Seite verlassen hast.
# These refusals prove no change on this attempt. More vault reasons come from the shared cause words.
refused = Der „{ -credential-vault }“ konnte die Änderung nicht speichern. Es wurde nichts geändert. Du kannst es noch einmal versuchen.
last_website = { $kind ->
        [login] Ein Login braucht mindestens eine Website.
       *[key] Ein Schlüssel braucht mindestens eine Website.
    }
limits = Der Tresor konnte nicht so viele Websites oder eine so lange Adresse speichern.
multi_host_off = { $kind ->
        [login] Dieser Tresor erlaubt keinen Login für mehrere Websites.
       *[key] Dieser Tresor erlaubt keinen Schlüssel für mehrere Websites.
    }
basic_off = Dieser Tresor erlaubt bei dieser Änderung keine Basic-Anmeldung.
ports_off = { $kind ->
        [login] Dieser Tresor kann keinen Login für diesen Port oder diese IP-Adresse speichern.
       *[key] Dieser Tresor kann keinen Schlüssel für diesen Port oder diese IP-Adresse speichern.
    }
home_elsewhere = { $kind ->
        [login] Ändere diesen Login auf dem Computer, der ihn verwahrt.
       *[key] Ändere diesen Schlüssel auf dem Computer, der ihn verwahrt.
    }
home_incomplete = { $kind ->
        [login] { $computer ->
                [unnamed] Der Computer ist noch nicht bereit, gespeicherte Logins zu ändern.
               *[other] { $computer } ist noch nicht bereit, gespeicherte Logins zu ändern.
            }
       *[key] { $computer ->
                [unnamed] Der Computer ist noch nicht bereit, gespeicherte Schlüssel zu ändern.
               *[other] { $computer } ist noch nicht bereit, gespeicherte Schlüssel zu ändern.
            }
    }
update_phone = Aktualisiere Alfonso auf diesem Telefon und versuche es erneut.
not_paired = Dieses Telefon ist nicht mehr mit dem Computer gekoppelt.
pairing_unavailable = Der Tresor konnte die Kopplung dieses Telefons nicht prüfen.
not_attested = { $kind ->
        [login] Diese Alfonso-Version kann keine Logins vom Telefon aus ändern.
       *[key] Diese Alfonso-Version kann keine Schlüssel vom Telefon aus ändern.
    }
sync_off = { $kind ->
        [login] { $computer ->
                [unnamed] Der Computer kann Änderungen an gespeicherten Logins gerade nicht teilen.
               *[other] { $computer } kann Änderungen an gespeicherten Logins gerade nicht teilen.
            }
       *[key] { $computer ->
                [unnamed] Der Computer kann Änderungen an gespeicherten Schlüsseln gerade nicht teilen.
               *[other] { $computer } kann Änderungen an gespeicherten Schlüsseln gerade nicht teilen.
            }
    }
no_connection = Keine Verbindung.
read_only = { $kind ->
        [login] Dieses Telefon kann keine Logins in diesem Tresor ändern.
       *[key] Dieses Telefon kann keine Schlüssel in diesem Tresor ändern.
    }
different_versions = { $kind ->
        [login] Wähle vor dem Ändern dieses Logins, welche Kopie du behalten möchtest.
       *[key] Wähle vor dem Ändern dieses Schlüssels, welche Kopie du behalten möchtest.
    }

# These permissions and automations will use the replacement value. “At least” excludes any counts on other computers.
# For the combined lines, $count is permissions and $other_count is automations.
keeps_permissions = { $kind ->
        [login] { $count ->
                [one] { NUMBER($count) } Berechtigung bleibt bestehen und nutzt das neue Passwort.
               *[other] { NUMBER($count) } Berechtigungen bleiben bestehen und nutzen das neue Passwort.
            }
       *[key] { $count ->
                [one] { NUMBER($count) } Berechtigung bleibt bestehen und nutzt den neuen Schlüssel.
               *[other] { NUMBER($count) } Berechtigungen bleiben bestehen und nutzen den neuen Schlüssel.
            }
    }
keeps_automations = { $kind ->
        [login] { $count ->
                [one] { NUMBER($count) } Automatisierung bleibt bestehen und nutzt das neue Passwort.
               *[other] { NUMBER($count) } Automatisierungen bleiben bestehen und nutzen das neue Passwort.
            }
       *[key] { $count ->
                [one] { NUMBER($count) } Automatisierung bleibt bestehen und nutzt den neuen Schlüssel.
               *[other] { NUMBER($count) } Automatisierungen bleiben bestehen und nutzen den neuen Schlüssel.
            }
    }
keeps_both = { $kind ->
        [login] { $count ->
                [one] { NUMBER($count) } Berechtigung
               *[other] { NUMBER($count) } Berechtigungen
            } und { $other_count ->
                [one] { NUMBER($other_count) } Automatisierung
               *[other] { NUMBER($other_count) } Automatisierungen
            } bleiben bestehen und nutzen das neue Passwort.
       *[key] { $count ->
                [one] { NUMBER($count) } Berechtigung
               *[other] { NUMBER($count) } Berechtigungen
            } und { $other_count ->
                [one] { NUMBER($other_count) } Automatisierung
               *[other] { NUMBER($other_count) } Automatisierungen
            } bleiben bestehen und nutzen den neuen Schlüssel.
    }
keeps_at_least_permissions = { $kind ->
        [login] { $count ->
                [one] Mindestens { NUMBER($count) } Berechtigung bleibt bestehen und nutzt das neue Passwort.
               *[other] Mindestens { NUMBER($count) } Berechtigungen bleiben bestehen und nutzen das neue Passwort.
            }
       *[key] { $count ->
                [one] Mindestens { NUMBER($count) } Berechtigung bleibt bestehen und nutzt den neuen Schlüssel.
               *[other] Mindestens { NUMBER($count) } Berechtigungen bleiben bestehen und nutzen den neuen Schlüssel.
            }
    }
keeps_at_least_automations = { $kind ->
        [login] { $count ->
                [one] Mindestens { NUMBER($count) } Automatisierung bleibt bestehen und nutzt das neue Passwort.
               *[other] Mindestens { NUMBER($count) } Automatisierungen bleiben bestehen und nutzen das neue Passwort.
            }
       *[key] { $count ->
                [one] Mindestens { NUMBER($count) } Automatisierung bleibt bestehen und nutzt den neuen Schlüssel.
               *[other] Mindestens { NUMBER($count) } Automatisierungen bleiben bestehen und nutzen den neuen Schlüssel.
            }
    }
keeps_at_least_both = { $kind ->
        [login] Mindestens { $count ->
                [one] { NUMBER($count) } Berechtigung
               *[other] { NUMBER($count) } Berechtigungen
            } und { $other_count ->
                [one] { NUMBER($other_count) } Automatisierung
               *[other] { NUMBER($other_count) } Automatisierungen
            } bleiben bestehen und nutzen das neue Passwort.
       *[key] Mindestens { $count ->
                [one] { NUMBER($count) } Berechtigung
               *[other] { NUMBER($count) } Berechtigungen
            } und { $other_count ->
                [one] { NUMBER($other_count) } Automatisierung
               *[other] { NUMBER($other_count) } Automatisierungen
            } bleiben bestehen und nutzen den neuen Schlüssel.
    }
