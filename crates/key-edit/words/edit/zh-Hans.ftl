# Labels on the saved key card and its edit page. “Replace” changes only the value, not the websites.
# The page also serves the saved login of a website: a user name with its password. [login] is for that, [key] for an API key.
# What is replaced there is the password. The whole saved thing is the login.
edit = 编辑…
websites = 网站
key = { $kind ->
        [login] 密码
       *[key] 密钥
    }
add = 添加网站…
remove = 移除
cancel = 取消
save_websites = 保存网站
replace = 替换…
replace_key = { $kind ->
        [login] 替换密码
       *[key] 替换密钥
    }
saved = 已保存
never_shown = 密钥不会显示。
# The same two beside the heading of a login’s password. They have lines of their own because some languages need other words there.
saved_password = 已保存
password_never_shown = 密码不会显示。
current_websites = 当前保存的网站
# These titles may name the saved key. $name is a name chosen by the person, not a website or a value.
edit_named = 编辑 { $name }
edit_unnamed = { $kind ->
        [login] 编辑登录信息
       *[key] 编辑密钥
    }
new_key = 新密钥
new_password = 新密码
new_key_for = { $name } 的新密钥
new_password_for = { $name } 的新密码
# The new value replaces the old one; $name is the computer's display name, supplied by the app.
goes_everywhere = 新值会在你的所有电脑上替换旧值。
goes_here = 新值会在那台电脑上替换旧值。
goes_named = 新值会在 { $name } 上替换旧值。
# Websites added or removed by the current draft. A Fonso is a person, not software referred to as “it”.
sites_added = { $kind ->
        [login] Fonso 在新网站上使用此登录信息前会先征求同意。
       *[key] Fonso 在新网站上使用密钥前会先征求同意。
    }
sites_removed = { $kind ->
        [login] Fonso 无法再在你移除的网站上使用此登录信息。
       *[key] Fonso 无法再在你移除的网站上使用密钥。
    }
sites_removed_shared = { $kind ->
        [login] Fonso 无法再在你移除的网站上使用此登录信息。其他电脑收到更改后也会停止使用。
       *[key] Fonso 无法再在你移除的网站上使用密钥。其他电脑收到更改后也会停止使用。
    }
question_too_long = 请减少一次添加的网站数量。
# Field errors, shown right under the address or value the person entered.
website_empty = 请输入网站。
address_space = 请移除地址中的空格和换行。
address_https = 请使用 HTTPS 地址。
address_user = 地址中不要包含用户名。
address_question = 请删除问号及其后面的内容。
address_fragment = 请删除 # 及其后面的内容。
address_form = 请检查网站地址。
address_long = 此地址过长。
address_star = 请检查星号的位置。
address_public = 星号不能涵盖任何人都可以注册的网站。
address_port = 请检查端口号。
address_login_port = 此登录地址中不要包含端口。
address_use_name = 请使用网站名称，而不是 IP 地址。
address_number = 请检查 IP 地址。
address_number_refused = 无法使用此 IP 地址。
address_twice = 此网站已在列表中。
value_long = 输入的内容过长。
password_unsendable = 密码包含无法发送的字符。
# The old copy on another computer. $computer, $first and $second name computers, or stand for an unnamed computer.
another_computer = 另一台电脑
another_computer_start = 另一台电脑
awaits = { $computer ->
        [unnamed] 正在更改…正在等待另一台电脑。
       *[other] 正在更改…正在等待 { $computer }。
    }
behind_one = { $computer ->
        [unnamed] 另一台电脑仍保留旧值。
       *[other] { $computer } 仍保留旧值。
    }
behind_two = { $first ->
        [unnamed] { $second ->
                [unnamed] 另外两台电脑仍保留旧值。
               *[other] 另一台电脑和 { $second } 仍保留旧值。
            }
       *[other] { $second ->
                [unnamed] { $first } 和另一台电脑仍保留旧值。
               *[other] { $first } 和 { $second } 仍保留旧值。
            }
    }
behind_many = 仍有 { NUMBER($count) } 台电脑保留旧值。
# The permission no longer covers everything this key can do. $sites is a list of addresses.
only_on = 仅限 { $sites }
no_coverage = 不再适用于任何网站
# A missing answer is not proof of failure or success. A changed notice is only for a known change.
changed = { $kind ->
        [login] 此登录信息已更改。请检查后再保存。
       *[key] 此密钥已更改。请检查后再保存。
    }
websites_stay = 你对网站的修改仍保留在输入框中。
value_stays = 新值仍保留在输入框中。
missing = { $kind ->
        [login] 此登录信息已不存在。
       *[key] 此密钥已不存在。
    }
not_reached = 请求未送达保险库。
unclear = 无法确定是否已保存。请检查后再试。
left_unclear = 无法确定你离开页面之前是否已保存。
# These refusals prove no change on this attempt. More vault reasons come from the shared cause words.
refused = “{ -credential-vault }”未能保存。没有任何更改。你可以重试。
last_website = { $kind ->
        [login] 登录信息至少需要一个网站。
       *[key] 密钥至少需要一个网站。
    }
limits = 保险库无法保存这么多网站或这么长的地址。
multi_host_off = { $kind ->
        [login] 这个保险库不允许在多个网站使用同一登录信息。
       *[key] 这个保险库不允许在多个网站使用同一个密钥。
    }
basic_off = 这个保险库不允许在本次更改中使用 Basic 登录。
ports_off = { $kind ->
        [login] 这个保险库无法为该端口或 IP 地址保存登录信息。
       *[key] 这个保险库无法为该端口或 IP 地址保存密钥。
    }
home_elsewhere = { $kind ->
        [login] 请在保管此登录信息的电脑上更改。
       *[key] 请在保管此密钥的电脑上更改。
    }
home_incomplete = { $kind ->
        [login] { $computer ->
                [unnamed] 那台电脑尚未准备好更改已保存的登录信息。
               *[other] { $computer } 尚未准备好更改已保存的登录信息。
            }
       *[key] { $computer ->
                [unnamed] 那台电脑尚未准备好更改已保存的密钥。
               *[other] { $computer } 尚未准备好更改已保存的密钥。
            }
    }
update_phone = 请更新此手机上的 Alfonso，然后重试。
not_paired = 此手机已不再与电脑配对。
pairing_unavailable = 保险库无法验证此手机的配对。
not_attested = { $kind ->
        [login] 此版本的 Alfonso 无法通过手机更改登录信息。
       *[key] 此版本的 Alfonso 无法通过手机更改密钥。
    }
sync_off = { $kind ->
        [login] { $computer ->
                [unnamed] 那台电脑目前无法共享对已保存登录信息的更改。
               *[other] { $computer } 目前无法共享对已保存登录信息的更改。
            }
       *[key] { $computer ->
                [unnamed] 那台电脑目前无法共享对已保存密钥的更改。
               *[other] { $computer } 目前无法共享对已保存密钥的更改。
            }
    }
no_connection = 未连接。
read_only = { $kind ->
        [login] 此手机无法更改这个保险库中的登录信息。
       *[key] 此手机无法更改这个保险库中的密钥。
    }
different_versions = { $kind ->
        [login] 请先选择要保留的副本，再更改此登录信息。
       *[key] 请先选择要保留的副本，再更改此密钥。
    }

# These permissions and automations will use the replacement value. “At least” excludes any counts on other computers.
# For the combined lines, $count is permissions and $other_count is automations.
keeps_permissions = { $kind ->
        [login] { NUMBER($count) } 项权限会保留并使用新密码。
       *[key] { NUMBER($count) } 项权限会保留并使用新密钥。
    }
keeps_automations = { $kind ->
        [login] { NUMBER($count) } 项自动化会保留并使用新密码。
       *[key] { NUMBER($count) } 项自动化会保留并使用新密钥。
    }
keeps_both = { $kind ->
        [login] { NUMBER($count) } 项权限和 { NUMBER($other_count) } 项自动化会保留并使用新密码。
       *[key] { NUMBER($count) } 项权限和 { NUMBER($other_count) } 项自动化会保留并使用新密钥。
    }
keeps_at_least_permissions = { $kind ->
        [login] 至少有 { NUMBER($count) } 项权限会保留并使用新密码。
       *[key] 至少有 { NUMBER($count) } 项权限会保留并使用新密钥。
    }
keeps_at_least_automations = { $kind ->
        [login] 至少有 { NUMBER($count) } 项自动化会保留并使用新密码。
       *[key] 至少有 { NUMBER($count) } 项自动化会保留并使用新密钥。
    }
keeps_at_least_both = { $kind ->
        [login] 至少有 { NUMBER($count) } 项权限和 { NUMBER($other_count) } 项自动化会保留并使用新密码。
       *[key] 至少有 { NUMBER($count) } 项权限和 { NUMBER($other_count) } 项自动化会保留并使用新密钥。
    }
