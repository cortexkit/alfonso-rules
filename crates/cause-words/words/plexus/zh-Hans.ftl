certificate_expired = { $services ->
        [missing] 这项服务的证书已过期或尚未生效。
       *[other] 连接不上 { $services }，因为有一个证书已过期或尚未生效。
    }
    .help = { $computer ->
        [here] 请检查这台电脑的日期和时间是否正确。
        [unnamed] 请检查那台电脑的日期和时间是否正确。
       *[other] 请检查 { $computer } 的日期和时间是否正确。
    }
certificate_untrusted = { $services ->
        [missing] 发起连接的电脑不信任这项服务的证书，因此无法连接。
       *[other] 连接不上 { $services }，因为发起连接的电脑不信任其中一张证书。
    }
    .help = { $computer ->
        [here] 如果你的网络或杀毒软件会查看连接内容，这台电脑也必须信任它的证书。
        [unnamed] 如果你的网络或杀毒软件会查看连接内容，那台电脑也必须信任它的证书。
       *[other] 如果你的网络或杀毒软件会查看连接内容，{ $computer } 也必须信任它的证书。
    }
certificate_wrong_host = { $services ->
        [missing] 回应的是另一台服务器，不是这项服务。
       *[other] 连接不上 { $services }，因为回应的是另一台服务器。
    }
    .help = 请检查地址，或询问管理你网络的人。
proxy_refused = { $services ->
        [missing] 你网络的代理服务器不让这个连接通过。
       *[other] 你网络的代理服务器不让与 { $services } 的连接通过。
    }
    .help = 请让管理你网络的人允许它。
proxy_sign_in = { $services ->
        [missing] 你网络的代理服务器要求登录，因此无法连接。
       *[other] 你网络的代理服务器要求登录，因此连接不上 { $services }。
    }
    .help = 请让管理你网络的人允许 { -cortexkit } 不登录就通过。
proxy_unreachable = { $services ->
        [missing] 你网络的代理服务器没有回应，因此无法连接。
       *[other] 你网络的代理服务器没有回应，因此连接不上 { $services }。
    }
    .help = { $computer ->
        [here] 请在这台电脑的网络设置中检查它的地址，或询问管理你网络的人。
        [unnamed] 请在那台电脑的网络设置中检查它的地址，或询问管理你网络的人。
       *[other] 请在 { $computer } 的网络设置中检查它的地址，或询问管理你网络的人。
    }
sign_in_elsewhere = { $services ->
        [missing] 这个登录保存在你的另一台电脑上，目前连接不上那台电脑。
       *[other] { $services } 的登录保存在你的另一台电脑上，目前连接不上那台电脑。
    }
    .help = 那台电脑开机后就能恢复使用。

asks_each_time = { $tool ->
        [missing] 这个工具可能会删除或破坏内容，因此每次都会询问你。
       *[other] { $tool } 可能会删除或破坏内容，因此每次都会询问你。
    }
busy = “{ -service-connections }”目前太忙。
    .help = 请稍后重试。
catching_up = { $computer ->
        [here] 这台电脑仍在接收你其他电脑上的权限。
        [unnamed] 那台电脑仍在接收你其他电脑上的权限。
       *[other] { $computer } 仍在接收你其他电脑上的权限。
    }
    .help = 请几分钟后重试。
changed_meanwhile = 内容在此期间有了变化，因此没有执行任何操作。
    .help = 请重新查看，再做决定。
check_not_completed = 身份验证没有完成，因此没有更改任何内容。
connection_gone = 这个连接已经不存在。
destination_unusable = { $kind ->
        [email] 这不是可以在这里使用的邮箱地址或域名。
        [web_host] 这不是可以在这里使用的网站地址。
       *[other] 这个内容不能在这里使用。
    }
device_unknown = { $computer ->
        [here] 这台电脑还不认识你的设备。
        [unnamed] 那台电脑还不认识你的设备。
       *[other] { $computer } 还不认识你的设备。
    }
    .help = 请几分钟后重试。两者都需要在线。
email_allowed_on_card = 这里不能允许发送邮件。
    .help = 请在邮件的批准卡片上允许，或在这里禁止。
fonso_gone = { $fonso ->
        [missing] 这个 Fonso 已经不存在。
        [unnamed] 这个 Fonso 已经不存在。
       *[other] { $fonso } 已经不存在。
    }
fonsos_unavailable = “{ -fonsos-and-projects }”没有回应，因此无法显示你的 Fonso。
    .help = 请稍后重试。
forbidden_everywhere = { $target ->
        [missing] 你已在所有电脑上禁止这样做。
       *[other] 你已在所有电脑上禁止 { $target }。
    }
    .help = 请先撤销这项禁止。
forbidden_here = { $target ->
        [missing] 你已禁止这样做。
       *[other] 你已禁止 { $target }。
    }
    .help = 请先撤销这项禁止。
keys_not_allowed = “{ -service-connections }”没有权限查看你在保险库中的密钥。
    .help = 请查看“{ -service-connections }”的权限。
key_gone = 你选择的密钥已经不存在。
    .help = 请选择另一个，或重新保存它。
keys_unavailable = “{ -credential-vault }”没有回应，因此无法读取你的密钥。
    .help = 请稍后重试。
local_program_changed = 你查看之后，这个程序的设置有了变化。
    .help = 请先重新查看，再决定是否允许。
limited_to_assigned_mail = 这个 Fonso 只能读取你分配给它的邮件。
local_program_gone = 设置中已经没有这个程序。
local_programs_failed = { $computer ->
        [here] 由于 { -cortexkit } 出错，无法显示这台电脑上提供工具的程序。
        [unnamed] 由于 { -cortexkit } 出错，无法显示那台电脑上提供工具的程序。
       *[other] 由于 { -cortexkit } 出错，无法显示 { $computer } 上提供工具的程序。
    }
    .help = 请查看有没有新版本。
local_programs_unavailable = { $computer ->
        [here] { -cortexkit } 的一个部分负责启动这台电脑上提供工具的程序，但目前连接不上它。
        [unnamed] { -cortexkit } 的一个部分负责启动那台电脑上提供工具的程序，但目前连接不上它。
       *[other] { -cortexkit } 的一个部分负责启动 { $computer } 上提供工具的程序，但目前连接不上它。
    }
    .help = 请稍后重试。
only_on_this_computer = { $computer ->
        [here] 这只能在这台电脑上的 Alfonso 应用中进行。
        [unnamed] 这只能在那台电脑上的 Alfonso 应用中进行。
       *[other] 这只能在 { $computer } 上的 Alfonso 应用中进行。
    }
permission_outdated = 你确认的内容已不是最新的，因此没有允许任何操作。
    .help = 请重新打开，再确认一次。
plugin_gone = { $plugin ->
        [missing] 电脑上已经没有这个插件。
       *[other] 电脑上已经没有插件 { $plugin }。
    }
public_mail_domain = 任何人都可以拥有 { $domain } 的邮箱地址，因此不能允许整个域名。
    .help = 请改为允许单个邮箱地址。
server_already_added = 你已经添加过这个服务器。
server_name_taken = 你添加的另一个服务器已经使用这个名称。
    .help = 请选择另一个名称。
shared_permissions_wait = 自上次启动以来，“{ -connected-devices }”一直没有响应，因此你为多台电脑授予的权限暂时在这台电脑上不生效。
shared_permissions_full = 适用于你所有电脑的权限已满，无法再添加。
    .help = 请撤销一些不再需要的权限。
too_many_rules = 这项服务的规则太多，无法全部显示。
    .help = 请移除一些不再需要的规则。
tool_changed = 服务在此期间更改了 { $tool }。
    .help = 请先重新查看，再决定是否允许。
tool_gone = 服务已不再提供 { $tool }。
tool_off = { $tool ->
        [missing] 这个工具已关闭，因此没有可以允许的内容。
       *[other] { $tool } 已关闭，因此没有可以允许的内容。
    }
    .help = 请先开启它。
tool_returns_secrets = { $tool } 会给出密码或密钥，因此不能允许它。

plugin_conflicts = { $other ->
        [missing] { $name ->
                [missing] 这个插件使用的一个名称已被占用。
               *[other] 这个插件使用的名称 { $name } 已被占用。
            }
       *[other] { $name ->
                [missing] { $other } 的工具已经使用了相同的名称。
               *[other] { $other } 已经使用名称 { $name }。
            }
    }
    .help = { $other ->
        [missing] 只有这个插件的发布者可以更改名称。
       *[other] 请先移除 { $other }。
    }
plugin_damaged = 这个插件的文件与发布者签名的文件不符，因此没有安装。
    .help = 请稍后重试。
plugin_invalid = 这个插件有一个只有发布者才能修复的错误。
plugin_review_slow = 检查这个插件用时太长。
    .help = 请重试。
plugin_unreadable = 未能读取这个插件的文件。
    .help = 请稍后重试。
sign_in_only_cortexkit = 目前只有来自 { -cortexkit } 的插件才能使用这类登录。
too_many_fonsos = 你的 Fonso 太多，一个问题里列不下。
    .help = 请让不再需要的 Fonso 退休。
too_many_plugins = 一次选择的插件太多。
    .help = 请少选一些。

answer_not_passed_on = { $computer ->
        [here] 你的其他电脑看不到哪些权限在这台电脑上有效，因为“{ -connected-devices }”已有一个多小时没有传递这项信息。
        [unnamed] 你的其他电脑看不到哪些权限在那台电脑上有效，因为“{ -connected-devices }”已有一个多小时没有传递这项信息。
       *[other] 你的其他电脑看不到哪些权限在 { $computer } 上有效，因为“{ -connected-devices }”已有一个多小时没有传递这项信息。
    }
    .help = 请检查“{ -connected-devices }”是否在运行。
bot_app_inactive = GitHub 机器人 { $bot } 还不能使用，因为它的登录没有生效。
    .help = 如果它在 GitHub 上的应用已被删除，请给这个 Fonso 一个新的机器人。
bot_has_several_apps = { $fonso ->
        [unnamed] GitHub 机器人 { $bot } 还不能使用：它的 Fonso 有多个新机器人，而一个 Fonso 只能有一个。
       *[other] GitHub 机器人 { $bot } 还不能使用：{ $fonso } 有多个新机器人，而一个 Fonso 只能有一个。
    }
    .help = 请删除你不需要的机器人。
bot_has_several_owners = { $fonso ->
        [unnamed] 某个 Fonso 的 GitHub 机器人有权访问多个所有者（{ $owners }）名下的代码仓库，因此机器人的权限没有更改。
       *[other] { $fonso } 的 GitHub 机器人有权访问多个所有者（{ $owners }）名下的代码仓库，因此机器人的权限没有更改。
    }
    .help = 请撤销已经不正确的权限。在此之前，机器人会保留现有的权限。
bot_home_unknown = { $computer ->
        [here] 至少有一个 GitHub 机器人无法从这台电脑发布内容，因为 { -cortexkit } 不知道它的 Fonso 在哪台电脑上。已持续 { $for }。
        [unnamed] 至少有一个 GitHub 机器人无法从那台电脑发布内容，因为 { -cortexkit } 不知道它的 Fonso 在哪台电脑上。已持续 { $for }。
       *[other] 至少有一个 GitHub 机器人无法从 { $computer } 发布内容，因为 { -cortexkit } 不知道它的 Fonso 在哪台电脑上。已持续 { $for }。
    }
    .help = 这通常会自行恢复。如果没有，请重新启动 { -cortexkit }。
bot_identity_taken = { $computer ->
        [here] GitHub 机器人 { $bot } 不能使用，因为这台电脑上已有一个身份相同的机器人。
        [unnamed] GitHub 机器人 { $bot } 不能使用，因为那台电脑上已有一个身份相同的机器人。
       *[other] GitHub 机器人 { $bot } 不能使用，因为 { $computer } 上已有一个身份相同的机器人。
    }
    .help = 请删除你不需要的那个。
bot_is_second = { $fonso ->
        [unnamed] GitHub 机器人 { $bot } 不能使用：它的 Fonso 已经有 { $other }，而一个 Fonso 只能有一个。
       *[other] GitHub 机器人 { $bot } 不能使用：{ $fonso } 已经有 { $other }，而一个 Fonso 只能有一个。
    }
    .help = 请删除你不需要的那个。
bot_permissions_waiting = { $computer ->
        [here] GitHub 机器人的新权限在这台电脑上还没有生效。
        [unnamed] GitHub 机器人的新权限在那台电脑上还没有生效。
       *[other] GitHub 机器人的新权限在 { $computer } 上还没有生效。
    }
    .help = 如果一直这样，请让 { -cortexkit } 自行检查。你以前允许的内容仍然有效。
bus_unreachable = “{ -service-connections }”已有 { $for } 连接不上“{ -message-bus }”。你的 Fonso 会晚一些收到提示。
    .help = 如果一直这样，请让 { -cortexkit } 自行检查。
denial_not_passed_on = 你的一项禁止在其他电脑上可能还没有生效，因为“{ -connected-devices }”还没有把它传过去。
    .help = 请检查“{ -connected-devices }”是否在运行。在它传过去之前，请直接在其他电脑上禁止。
fault_recovered = “{ -service-connections }”出过错，已自行修复。
github_app_sign_in = 收不到 GitHub 的提示，因为 { -cortexkit } 的 GitHub 应用已断开连接。
    .help = 请重新连接 GitHub。
github_key_sign_in = { $repositories ->
        [missing] GitHub 不再接受已保存的密钥，因此 Fonso 无法读取失败构建的日志。
       *[other] GitHub 不再接受已保存的密钥，因此不再收到来自 { $repositories } 的提示。
    }
    .help = 请保存一个新密钥。
hub_unreachable = { $computer ->
        [here] GitHub 的提示已有 { $for } 无法送达这台电脑。它们会晚一些到。
        [unnamed] GitHub 的提示已有 { $for } 无法送达那台电脑。它们会晚一些到。
       *[other] GitHub 的提示已有 { $for } 无法送达 { $computer }。它们会晚一些到。
    }
    .help = 如果一直这样，请让 { -cortexkit } 自行检查。
newer_version_for_denial = { $computer ->
        [here] 你在另一台电脑上的一项禁止无法在这台电脑上读取，因此在这里没有生效。
        [unnamed] 你的一项禁止无法在那台电脑上读取，因此在那里没有生效。
       *[other] 你在另一台电脑上的一项禁止无法在 { $computer } 上读取，因此在那里没有生效。
    }
    .help = 请更新“{ -service-connections }”。
newer_version_for_device = { $computer ->
        [here] 你的一台设备或电脑无法在这台电脑上得到验证。
        [unnamed] 你的一台设备或电脑无法在那台电脑上得到验证。
       *[other] 你的一台设备或电脑无法在 { $computer } 上得到验证。
    }
    .help = { $computer ->
        [here] 请更新“{ -service-connections }”。在此之前，用那台设备确认的新权限在这里不生效。以前的权限仍然有效。
        [unnamed] 请更新“{ -service-connections }”。在此之前，用那台设备确认的新权限在那里不生效。以前的权限仍然有效。
       *[other] 请更新“{ -service-connections }”。在此之前，用那台设备确认的新权限在那里不生效。以前的权限仍然有效。
    }
not_watching = 你的电脑都没有关注 GitHub 的动态，因此收不到那里的提示。
    .help = 如果超过一分钟还是这样，请选定由哪台电脑关注 GitHub 的动态，并在那台电脑上运行命令。
notices_failing = 目前无法把提示传给你的 Fonso。它会自动重试。
notices_skipped = 有 { $count } 条提示未能传递，已跳过。
notices_stopped = 提示不再传给你的 Fonso。
    .help = 请重新启动“{ -service-connections }”。
reading_fails = { $subject ->
        [builds] 无法在 GitHub 上读取 { $repositories } 的构建，因此没有相关提示。
        [issues] 无法在 GitHub 上读取 { $repositories } 的议题，因此没有相关提示。
        [pull_requests] 无法在 GitHub 上读取 { $repositories } 的拉取请求，因此没有相关提示。
        [releases] 无法在 GitHub 上读取 { $repositories } 的发布版本，因此没有相关提示。
       *[other] 无法在 GitHub 上读取 { $repositories } 的某些内容，因此没有相关提示。
    }
    .help = 每小时会重试一次。如果一直这样，已保存的密钥可能缺少 GitHub 上的某项权限。
relay_not_for_account = 你的账户不能通过 { -cortexkit } 接收 GitHub 的提示。
    .help = 请重新连接 GitHub。
relay_replaced = GitHub 的提示现在由你的另一台电脑接收。
relay_sign_in = { -cortexkit } 不再接受用于 GitHub 提示的登录。
    .help = 请重新连接 GitHub。
relay_silent = 目前 GitHub 的提示不会立即送达，而是每隔几分钟查看一次。
relay_unreachable = 目前收不到 GitHub 的提示。
    .help = 它会自动重试。提示最多保留 7 天，之后就会丢失。
removal_not_passed_on = 你撤销的一项权限在其他电脑上可能仍然有效，因为“{ -connected-devices }”已有一个多小时没有把这次撤销传过去。
    .help = 请检查“{ -connected-devices }”是否在运行。在它传过去之前，请直接在其他电脑上撤销这项权限。
repositories_unknown = 无法关注 { $repositories } 的动态，因为“GitHub Actions”连接已被移除。
    .help = 请移除已保存的 GitHub 密钥，然后重新保存。
repositories_unreadable = 已保存的 GitHub 密钥无法读取 { $repositories }，因此收不到那里的提示。
    .help = 请在 GitHub 上授予这个密钥访问权限，或保存另一个密钥。
service_changed_tools = { $affects ->
        [notices] { $service } 更改了“{ -service-connections }”需要的内容，因此来自那里的一些提示无法送达。
        [code_search] { $service } 更改了“{ -service-connections }”需要的内容，因此无法搜索公开代码。
       *[other] { $service } 更改了“{ -service-connections }”需要的内容，因此无法用它进行网页搜索。
    }
    .help = 请更新“{ -service-connections }”。
service_lost_tools = { $affects ->
        [notices] { $service } 目前没有提供“{ -service-connections }”需要的内容，因此来自那里的一些提示无法送达。
        [code_search] { $service } 目前没有提供“{ -service-connections }”需要的内容，因此无法搜索公开代码。
       *[other] { $service } 目前没有提供“{ -service-connections }”需要的内容，因此无法用它进行网页搜索。
    }
sign_in_broken = { $services } 的登录或密钥已失效。
    .help = 请重新登录，或重新保存密钥。
starting = “{ -service-connections }”正在启动。
vault_too_old = GitHub 机器人无法使用，因为“{ -credential-vault }”的版本太旧，不适用于当前运行的“{ -service-connections }”版本。
    .help = 请更新“{ -credential-vault }”。
watched_elsewhere = { $watcher ->
        [missing] 你的另一台电脑正在关注 GitHub 的动态。
        [unnamed] 你的另一台电脑正在关注 GitHub 的动态。
       *[other] { $watcher } 正在为你的所有电脑关注 GitHub 的动态。
    }
watching_not_allowed = 还没有开始关注 GitHub 的动态，因为“{ -fonsos-and-projects }”没有允许。
    .help = 通常用不了一分钟。
watching_stalled = 已有 { $for } 没有查看 GitHub 和其他服务的动态。
    .help = 如果一直这样，请让 { -cortexkit } 自行检查。
watching_stopped = 不再关注 GitHub 和其他服务的动态。
    .help = 请重新启动“{ -service-connections }”。
watching_through_app = { $watched ->
        [missing] 正在通过 { -cortexkit } 的应用关注 GitHub 的动态。
       *[other] { $repositories ->
                [missing] 正在通过 { -cortexkit } 的应用关注 GitHub 的动态。
               *[other] 正在通过 { -cortexkit } 的 GitHub 应用关注 { $repositories } 个代码仓库中的 { $watched } 个。
            }
    }

add_local_servers = { $computer ->
        [here] { $servers } 曾在你以前的电脑上运行，还不能在这台电脑上启动。
        [unnamed] { $servers } 曾在你以前的电脑上运行，还不能在那台电脑上启动。
       *[other] { $servers } 曾在你以前的电脑上运行，还不能在 { $computer } 上启动。
    }
    .help = 请用原来的名称重新添加为 MCP 服务器。

catalog_unreadable = “{ -service-connections }”无法启动，因为读不出存放各项服务的文件。
    .help = 请让 { -cortexkit } 重新放好这些文件。
list_damaged = “{ -service-connections }”无法启动，因为已撤销权限的列表已损坏（{ $files }）。
    .help = 请把损坏的文件移出 { $folder }，然后重新启动“{ -service-connections }”。如果你恢复过较旧的数据库，请随后立即检查你的权限：一些已撤销的权限可能重新生效。

damaged_backup = 这份备份中有一个文件已损坏，因此“{ -service-connections }”没有恢复任何内容。
    .help = 这里没有任何更改。请选择另一份备份。
tool_on_plugin = { $plugin } 中的 { $tool }
allow_tool_once = 要允许 { $tool } 用这里显示的内容在 { $plugin } 中运行一次吗？
allow_tool_once_cut = 要允许 { $tool } 在 { $plugin } 中运行一次吗？要发送的内容太长，这里没有全部显示。
secret_is_hidden = 有一处看起来像密码或密钥的内容也会发送，只是在这里隐藏了。
reads_only = 这个工具只读取 { $plugin } 中的数据，不会更改任何内容。
changes_data = 这个工具会更改 { $plugin } 中的数据。
can_delete_data = 这个工具可能会删除或覆盖 { $plugin } 中的数据。这些更改不一定能撤销。
may_change_data = { $plugin } 没有说明这个工具是否会更改数据。
service_asks_too = { $plugin } 要求你先确认，然后才会回应。
action = 操作
use_plugin_for = 用“{ $plugin }”执行 { $tool }
effect = 影响
effect_reads = 只读取数据
effect_changes = 会更改数据
effect_deletes = 可能会删除数据
effect_unknown = 未知
allow_once = 允许一次
do_not_allow = 不允许
always_allow_this = { $where ->
        [missing] 始终允许 { $fonso } 使用这个工具
       *[this_computer] 始终允许 { $fonso } 在这台电脑上使用这个工具
    }
always_allow_this_fonso = { $where ->
        [missing] 始终允许这个 Fonso 使用这个工具
       *[this_computer] 始终允许这个 Fonso 在这台电脑上使用这个工具
    }
always_allow_this_fonsos_emails = { $where ->
        [missing] 始终允许这个 Fonso 向 { $address } 发送邮件
       *[this_computer] 始终允许这个 Fonso 在这台电脑上向 { $address } 发送邮件
    }
will_send = 将要发送
what_it_sends = 发送的内容
tool_in_plugin = { $plugin } 中的 { $tool }
preview_is_cut = 这里没有显示全部内容，只显示了前 { $shown }，总共 { $total }。全部内容都会发送。
unseen_characters = 看不见的字符会显示为代码，例如 \u202e。
sends_nothing = （不发送任何内容）

send_email_with = 用 { $plugin } 发送邮件
send_this_email_with = 要用 { $plugin } 发送这封邮件吗？
send = 发送
do_not_send = 不发送
always_allow_emails = { $where ->
        [missing] 始终允许 { $fonso } 向 { $address } 发送邮件
       *[this_computer] 始终允许 { $fonso } 在这台电脑上向 { $address } 发送邮件
    }
signature = 签名
none_added = 未添加
email = 邮件

needs_more_access = { $plugin } 需要更多访问权限
needs_permission_at = { $plugin } 需要在 { $service } 上获得权限
needs_another_permission = { $plugin } 还需要一项权限
wants_to_use_tool = { $fonso } 想使用 { $plugin } 中的“{ $tool }”。
a_fonso_wants_tool = 有一个 Fonso 想使用 { $plugin } 中的“{ $tool }”。
a_fonso_wants_plugin = 有一个 Fonso 想使用 { $plugin }。
sign_in_lacks_it = 目前的登录还不允许这样做。
your_sign_in_lacks_it = 你的 { $service } 登录还不允许这样做。
signed_in_without = 你已登录 { $service }，但那里还没有勾选：{ $missing }。
signed_in_without_permissions = { $how ->
        [tick] 你已登录 { $service }，但那里还没有勾选：{ WORDS($permissions, -plexus-permission) }。
       *[allow] 你已登录 { $service }，但那里还没有允许：{ WORDS($permissions, -plexus-permission) }。
    }
you_decide_there = 由你在 { $service } 自己的页面上决定，只有在那里才能添加权限。
missing = 缺少的内容
missing_permissions = { WORDS($permissions, -plexus-permission) }
and_more = 以及另外 { $count } 项
counts_for = 适用于
every_fonso_with = 所有可以使用 { $plugin } 的 Fonso
on_that_page = 在那个页面上
tick_each_box = 请勾选每项权限；{ $service } 可能不会替你勾选
choose_allow = 请在那里确认
tick_the_missing = { $count ->
        [1] 请勾选缺少的权限；{ $service } 可能不会替你勾选
       *[other] 请勾选缺少的 { $count } 项权限；{ $service } 可能不会替你勾选
    }
tick_again = 请勾选“{ $missing }”，并重新勾选你以前允许过的内容。页面可能没有记住它们。
tick_all_again = 请勾选缺少的内容，并重新勾选你以前允许过的内容。页面可能没有记住它们。
also_waiting = 也在等待
waiting_fonsos = { $fonsos }
waiting_count = { $count } 个 Fonso
add_permission = 添加权限…
add_access = 添加访问权限…
not_now = 暂不
do_not_ask_again = 不再询问
after_do_not_ask = “不再询问”对所有 Fonso 都有效。此后，需要这项权限的工具会从它们的工具列表中消失，直到你在插件的页面上重新开启询问。

calls_service = 连接到 { $host }
sign_in_with = { $how ->
       *[oauth] 你需要在服务自己的页面上登录
        [api_key] 需要你的 API 密钥
        [none] 不需要登录
    }
server_tools_ask_first = 连接后会列出它的工具。每个工具都会先询问你，除非服务标明它只读取数据。
server_tools_with_exceptions = 连接后会列出它的工具。会更改数据的工具会先询问你。如果服务标明以下工具不会删除或覆盖任何内容，它们就不会询问：{ $tools }。
sign_in_access = 登录的权限：{ WORDS($permissions, -plexus-permission) }
sign_in_access_names = 登录的权限：{ $names }
already_installed = { $plugin }：已安装，不会改变。
no_service_connection = 不会添加与任何服务的连接。
skill_has_scripts = 技能“{ $skill }”包含脚本文件。这些脚本不会自动运行，但 Fonso 可以运行它们。
skills_have_scripts = 以下技能包含脚本文件：{ $skills }。这些脚本不会自动运行，但 Fonso 可以运行它们。
which_fonsos_may_use = 哪些 Fonso 可以使用 { $plugins }？
which_fonsos_after_update = 这次更新后，哪些 Fonso 可以使用 { $plugins }？没有选中的 Fonso 会失去访问权限。
more_fonsos_may_use = 要让更多 Fonso 访问 { $plugin } 吗？
keep_their_access = 已经有访问权限的 Fonso 会保留权限。

# --- Rows on the page of the permissions

row_can_use_plugin = 可以使用 { $plugin }。
row_tool = { $plugin }：{ $tool }
row_all_tools = { $plugin }：所有工具
row_may_use_tool = { $who } 可以使用 { $plugin } 中的“{ $tool }”，无需询问你
row_may_use_tool_for = { $place ->
        [subdomains] { $who } 在目标为 { $address } 或其任何子域名时可以使用 { $plugin } 中的“{ $tool }”，无需询问你
        [everyone_at] { $who } 在目标为 { $address } 的任何邮箱地址时可以使用 { $plugin } 中的“{ $tool }”，无需询问你
       *[exact] { $who } 在目标为 { $address } 时可以使用 { $plugin } 中的“{ $tool }”，无需询问你
    }
row_may_use_all = { $who } 可以使用 { $plugin } 中的所有工具，无需询问你
row_may_use_all_for = { $place ->
        [subdomains] { $who } 在目标为 { $address } 或其任何子域名时可以使用 { $plugin } 中的所有工具，无需询问你
        [everyone_at] { $who } 在目标为 { $address } 的任何邮箱地址时可以使用 { $plugin } 中的所有工具，无需询问你
       *[exact] { $who } 在目标为 { $address } 时可以使用 { $plugin } 中的所有工具，无需询问你
    }
row_may_do = { $address ->
        [missing] { $who } 可以执行以下操作，无需询问你：“{ $what }”
       *[other] { $place ->
                [missing] { $who } 可以执行以下操作，无需询问你：“{ $what }”
                [subdomains] { $who } 在目标为 { $address } 或其任何子域名时可以执行以下操作，无需询问你：“{ $what }”
                [everyone_at] { $who } 在目标为 { $address } 的任何邮箱地址时可以执行以下操作，无需询问你：“{ $what }”
               *[exact] { $who } 在目标为 { $address } 时可以执行以下操作，无需询问你：“{ $what }”
            }
    }
row_may_not_use_tool = { $who } 不能使用 { $plugin } 中的“{ $tool }”
row_may_not_use_tool_for = { $place ->
        [subdomains] { $who } 在目标为 { $address } 或其任何子域名时不能使用 { $plugin } 中的“{ $tool }”
        [everyone_at] { $who } 在目标为 { $address } 的任何邮箱地址时不能使用 { $plugin } 中的“{ $tool }”
       *[exact] { $who } 在目标为 { $address } 时不能使用 { $plugin } 中的“{ $tool }”
    }
row_may_not_use_all = { $who } 不能使用 { $plugin } 中的任何工具
row_may_not_use_all_for = { $place ->
        [subdomains] { $who } 在目标为 { $address } 或其任何子域名时不能使用 { $plugin } 中的任何工具
        [everyone_at] { $who } 在目标为 { $address } 的任何邮箱地址时不能使用 { $plugin } 中的任何工具
       *[exact] { $who } 在目标为 { $address } 时不能使用 { $plugin } 中的任何工具
    }
row_may_not_do = { $address ->
        [missing] { $who } 不能执行以下操作：“{ $what }”
       *[other] { $place ->
                [missing] { $who } 不能执行以下操作：“{ $what }”
                [subdomains] { $who } 在目标为 { $address } 或其任何子域名时不能执行以下操作：“{ $what }”
                [everyone_at] { $who } 在目标为 { $address } 的任何邮箱地址时不能执行以下操作：“{ $what }”
               *[exact] { $who } 在目标为 { $address } 时不能执行以下操作：“{ $what }”
            }
    }
row_may_use_tool_any = 所有 Fonso 都可以使用 { $plugin } 中的“{ $tool }”，无需询问你
row_may_use_tool_for_any = { $place ->
        [subdomains] 所有 Fonso 在目标为 { $address } 或其任何子域名时都可以使用 { $plugin } 中的“{ $tool }”，无需询问你
        [everyone_at] 所有 Fonso 在目标为 { $address } 的任何邮箱地址时都可以使用 { $plugin } 中的“{ $tool }”，无需询问你
       *[exact] 所有 Fonso 在目标为 { $address } 时都可以使用 { $plugin } 中的“{ $tool }”，无需询问你
    }
row_may_use_all_any = 所有 Fonso 都可以使用 { $plugin } 中的所有工具，无需询问你
row_may_use_all_for_any = { $place ->
        [subdomains] 所有 Fonso 在目标为 { $address } 或其任何子域名时都可以使用 { $plugin } 中的所有工具，无需询问你
        [everyone_at] 所有 Fonso 在目标为 { $address } 的任何邮箱地址时都可以使用 { $plugin } 中的所有工具，无需询问你
       *[exact] 所有 Fonso 在目标为 { $address } 时都可以使用 { $plugin } 中的所有工具，无需询问你
    }
row_may_do_any = { $address ->
        [missing] 所有 Fonso 都可以执行以下操作，无需询问你：“{ $what }”
       *[other] { $place ->
                [missing] 所有 Fonso 都可以执行以下操作，无需询问你：“{ $what }”
                [subdomains] 所有 Fonso 在目标为 { $address } 或其任何子域名时都可以执行以下操作，无需询问你：“{ $what }”
                [everyone_at] 所有 Fonso 在目标为 { $address } 的任何邮箱地址时都可以执行以下操作，无需询问你：“{ $what }”
               *[exact] 所有 Fonso 在目标为 { $address } 时都可以执行以下操作，无需询问你：“{ $what }”
            }
    }
row_may_not_use_tool_any = 任何 Fonso 都不能使用 { $plugin } 中的“{ $tool }”
row_may_not_use_tool_for_any = { $place ->
        [subdomains] 任何 Fonso 在目标为 { $address } 或其任何子域名时都不能使用 { $plugin } 中的“{ $tool }”
        [everyone_at] 任何 Fonso 在目标为 { $address } 的任何邮箱地址时都不能使用 { $plugin } 中的“{ $tool }”
       *[exact] 任何 Fonso 在目标为 { $address } 时都不能使用 { $plugin } 中的“{ $tool }”
    }
row_may_not_use_all_any = 任何 Fonso 都不能使用 { $plugin } 中的任何工具
row_may_not_use_all_for_any = { $place ->
        [subdomains] 任何 Fonso 在目标为 { $address } 或其任何子域名时都不能使用 { $plugin } 中的任何工具
        [everyone_at] 任何 Fonso 在目标为 { $address } 的任何邮箱地址时都不能使用 { $plugin } 中的任何工具
       *[exact] 任何 Fonso 在目标为 { $address } 时都不能使用 { $plugin } 中的任何工具
    }
row_may_not_do_any = { $address ->
        [missing] 任何 Fonso 都不能执行以下操作：“{ $what }”
       *[other] { $place ->
                [missing] 任何 Fonso 都不能执行以下操作：“{ $what }”
                [subdomains] 任何 Fonso 在目标为 { $address } 或其任何子域名时都不能执行以下操作：“{ $what }”
                [everyone_at] 任何 Fonso 在目标为 { $address } 的任何邮箱地址时都不能执行以下操作：“{ $what }”
               *[exact] 任何 Fonso 在目标为 { $address } 时都不能执行以下操作：“{ $what }”
            }
    }
row_may_use_tool_no_fonso = 不属于任何 Fonso 的工具调用可以使用 { $plugin } 中的“{ $tool }”，无需询问你
row_may_use_tool_for_no_fonso = { $place ->
        [subdomains] 不属于任何 Fonso 的工具调用在目标为 { $address } 或其任何子域名时可以使用 { $plugin } 中的“{ $tool }”，无需询问你
        [everyone_at] 不属于任何 Fonso 的工具调用在目标为 { $address } 的任何邮箱地址时可以使用 { $plugin } 中的“{ $tool }”，无需询问你
       *[exact] 不属于任何 Fonso 的工具调用在目标为 { $address } 时可以使用 { $plugin } 中的“{ $tool }”，无需询问你
    }
row_may_use_all_no_fonso = 不属于任何 Fonso 的工具调用可以使用 { $plugin } 中的所有工具，无需询问你
row_may_use_all_for_no_fonso = { $place ->
        [subdomains] 不属于任何 Fonso 的工具调用在目标为 { $address } 或其任何子域名时可以使用 { $plugin } 中的所有工具，无需询问你
        [everyone_at] 不属于任何 Fonso 的工具调用在目标为 { $address } 的任何邮箱地址时可以使用 { $plugin } 中的所有工具，无需询问你
       *[exact] 不属于任何 Fonso 的工具调用在目标为 { $address } 时可以使用 { $plugin } 中的所有工具，无需询问你
    }
row_may_do_no_fonso = { $address ->
        [missing] 不属于任何 Fonso 的工具调用可以执行以下操作，无需询问你：“{ $what }”
       *[other] { $place ->
                [missing] 不属于任何 Fonso 的工具调用可以执行以下操作，无需询问你：“{ $what }”
                [subdomains] 不属于任何 Fonso 的工具调用在目标为 { $address } 或其任何子域名时可以执行以下操作，无需询问你：“{ $what }”
                [everyone_at] 不属于任何 Fonso 的工具调用在目标为 { $address } 的任何邮箱地址时可以执行以下操作，无需询问你：“{ $what }”
               *[exact] 不属于任何 Fonso 的工具调用在目标为 { $address } 时可以执行以下操作，无需询问你：“{ $what }”
            }
    }
row_may_not_use_tool_no_fonso = 不属于任何 Fonso 的工具调用不能使用 { $plugin } 中的“{ $tool }”
row_may_not_use_tool_for_no_fonso = { $place ->
        [subdomains] 不属于任何 Fonso 的工具调用在目标为 { $address } 或其任何子域名时不能使用 { $plugin } 中的“{ $tool }”
        [everyone_at] 不属于任何 Fonso 的工具调用在目标为 { $address } 的任何邮箱地址时不能使用 { $plugin } 中的“{ $tool }”
       *[exact] 不属于任何 Fonso 的工具调用在目标为 { $address } 时不能使用 { $plugin } 中的“{ $tool }”
    }
row_may_not_use_all_no_fonso = 不属于任何 Fonso 的工具调用不能使用 { $plugin } 中的任何工具
row_may_not_use_all_for_no_fonso = { $place ->
        [subdomains] 不属于任何 Fonso 的工具调用在目标为 { $address } 或其任何子域名时不能使用 { $plugin } 中的任何工具
        [everyone_at] 不属于任何 Fonso 的工具调用在目标为 { $address } 的任何邮箱地址时不能使用 { $plugin } 中的任何工具
       *[exact] 不属于任何 Fonso 的工具调用在目标为 { $address } 时不能使用 { $plugin } 中的任何工具
    }
row_may_not_do_no_fonso = { $address ->
        [missing] 不属于任何 Fonso 的工具调用不能执行以下操作：“{ $what }”
       *[other] { $place ->
                [missing] 不属于任何 Fonso 的工具调用不能执行以下操作：“{ $what }”
                [subdomains] 不属于任何 Fonso 的工具调用在目标为 { $address } 或其任何子域名时不能执行以下操作：“{ $what }”
                [everyone_at] 不属于任何 Fonso 的工具调用在目标为 { $address } 的任何邮箱地址时不能执行以下操作：“{ $what }”
               *[exact] 不属于任何 Fonso 的工具调用在目标为 { $address } 时不能执行以下操作：“{ $what }”
            }
    }
row_may_email = { $place ->
        [exact] { $address ->
                [missing] { $who } 可以从 { $from } 向一个此处未注明的地址发送邮件，无需询问你
               *[other] { $who } 可以从 { $from } 向 { $address } 发送邮件，无需询问你
            }
        [everyone_at] { $address ->
                [missing] { $who } 可以从 { $from } 向一个此处未注明的域名的任何人发送邮件，无需询问你
               *[other] { $who } 可以从 { $from } 向 { $address } 的任何人发送邮件，无需询问你
            }
       *[anyone] { $who } 可以从 { $from } 向任何人发送邮件，无需询问你
    }
row_may_not_email = { $place ->
        [exact] { $address ->
                [missing] { $who } 不能从 { $from } 向一个此处未注明的地址发送邮件
               *[other] { $who } 不能从 { $from } 向 { $address } 发送邮件
            }
        [everyone_at] { $address ->
                [missing] { $who } 不能从 { $from } 向一个此处未注明的域名的任何人发送邮件
               *[other] { $who } 不能从 { $from } 向 { $address } 的任何人发送邮件
            }
       *[anyone] { $who } 不能从 { $from } 向任何人发送邮件
    }
row_connections = “{ $label }”连接
row_label_use = 可以在 { $connections } 个连接上使用 { $actions } 项操作。
row_label_check = 可以检查 { $connections } 个连接有没有变化。
row_label_events = 可以读取 { $connections } 个连接上发生过的事情。
row_web_search = 网页搜索
row_code_search = GitHub 代码搜索
row_can_search_web = 可以搜索网页。
row_can_search_code = 可以搜索 GitHub 上的公开代码。
row_paired_search_web = 可以搜索网页
row_paired_search_code = 可以搜索公开代码
row_paired_read = 可以读取 { $plugin } 中的数据
row_paired_change = 可以在 { $plugin } 中进行更改
row_paired_never_search_web = 永远不能搜索网页
row_paired_never_search_code = 永远不能搜索公开代码
row_paired_never_read = 永远不能读取 { $plugin } 中的数据
row_paired_never_change = 永远不能在 { $plugin } 中进行更改
row_bot_speak_heading = 以 { $bot } 的身份发言
row_bot_speak = { $bot } 可以评论、审阅、编辑、关闭和重新打开议题和拉取请求，并添加表情回应。目前它没有代码仓库。
row_bot_speak_on_heading = 以 { $bot } 的身份在 { $repositories } 中发言
row_bot_speak_on = { $bot } 可以在 { $repositories } 中评论、审阅、编辑、关闭和重新打开议题和拉取请求，并添加表情回应。
row_bot_issues_heading = 以 { $bot } 的身份创建议题
row_bot_issues = { $bot } 可以创建新议题。目前它没有代码仓库。
row_bot_issues_on = { $bot } 可以在 { $repositories } 中创建新议题。
row_bot_pull_requests_heading = 以 { $bot } 的身份创建拉取请求
row_bot_pull_requests = { $bot } 可以创建新的拉取请求。目前它没有代码仓库。
row_bot_pull_requests_on = { $bot } 可以在 { $repositories } 中创建新的拉取请求。
row_bot_default = 可以用 { $bot } 的身份读取议题和评论，并添加表情回应
row_catching_up = { $computer ->
        [here] 尚未生效：这台电脑仍在接收你其他电脑上的权限。在完成之前，会先询问你。
        [unnamed] 尚未生效：那台电脑仍在接收你其他电脑上的权限。在完成之前，会先询问你。
       *[other] 尚未生效：{ $computer } 仍在接收你其他电脑上的权限。在完成之前，会先询问你。
    }
fonso_not_made_here = { $computer ->
        [here] 有一个 Fonso 现在在这台电脑上，如果恢复这个备份，它会丢失较新的数据，因此未作任何更改。
        [unnamed] 有一个 Fonso 现在在那台电脑上，如果恢复这个备份，它会丢失较新的数据，因此未作任何更改。
       *[other] 有一个 Fonso 现在在 { $computer } 上，如果恢复这个备份，它会丢失较新的数据，因此未作任何更改。
    }
    .help = 请在另一台电脑上恢复这个备份，或先把这个 Fonso 迁移到另一台电脑。
mail_limits_unknown = “{ -service-connections }”刚刚启动，还不知道这个 Fonso 可以使用哪些邮件。
    .help = 请稍后重试。

ask_let_use_plugin = 允许 { $fonso } 使用 { $plugin }
    .alone = 允许 { $fonso } 使用 { $plugin } 吗？
ask_stop_plugin = 不再允许 { $fonso } 使用 { $plugin }
    .alone = 不再允许 { $fonso } 使用 { $plugin } 吗？
ask_let_use_tool = 允许 { $fonso } 使用 { $plugin } 中的工具“{ $tool }”，无需询问你
    .alone = 允许 { $fonso } 使用 { $plugin } 中的工具“{ $tool }”而无需询问你吗？
ask_let_email = 允许 { $fonso } 用 { $plugin } 向 { $address } 发送邮件，无需询问你
    .alone = 允许 { $fonso } 用 { $plugin } 向 { $address } 发送邮件而无需询问你吗？
ask_let_all_use_tool = 允许所有使用 { $plugin } 的 Fonso 运行“{ $tool }”，无需询问你
    .alone = 允许所有使用 { $plugin } 的 Fonso 运行“{ $tool }”而无需询问你吗？
ask_let_all_read = 允许所有使用 { $plugin } 的 Fonso 用它读取数据，不用问你。Fonso 更改前仍会问你
    .alone = 允许所有使用 { $plugin } 的 Fonso 用它读取数据而不用问你吗？Fonso 更改前仍会问你。
ask_unblock_tool = 不再阻止 { $plugin } 中的“{ $tool }”。工具会先问你，除非你已选“始终允许”
    .alone = 不再阻止 { $plugin } 中的“{ $tool }”吗？工具会先问你，除非你已选“始终允许”。
ask_add_server = 添加 MCP 服务器“{ $plugin }”（{ $place }）。目前还没有 Fonso 可以使用它
    .alone = 添加 MCP 服务器“{ $plugin }”（{ $place }）吗？目前还没有 Fonso 可以使用它。
ask_add_server_for = 为 { $fonsos } 添加 MCP 服务器“{ $plugin }”（{ $place }）
    .alone = 为 { $fonsos } 添加 MCP 服务器“{ $plugin }”（{ $place }）吗？
ask_let_use_program = 允许 { $fonsos } 使用本地程序“{ $plugin }”（{ $command }）
    .alone = 允许 { $fonsos } 使用本地程序“{ $plugin }”（{ $command }）吗？
ask_accept_program = 接受已更改的本地程序“{ $plugin }”（{ $command }）
    .alone = 接受已更改的本地程序“{ $plugin }”（{ $command }）吗？
ask_accept_program_for = 为 { $fonsos } 接受已更改的本地程序“{ $plugin }”（{ $command }）
    .alone = 为 { $fonsos } 接受已更改的本地程序“{ $plugin }”（{ $command }）吗？
ask_accept_program_and_tools = 接受已更改的本地程序“{ $plugin }”（{ $command }），并批准 { $count } 个工具
    .alone = 接受已更改的本地程序“{ $plugin }”（{ $command }），并批准 { $count } 个工具吗？
ask_approve_tools = 批准“{ $plugin }”中的以下工具：{ $tools }
    .alone = 批准“{ $plugin }”中的以下工具（{ $tools }）吗？
ask_turn_on_tool = 重新启用 { $plugin } 中的工具“{ $tool }”
    .alone = 重新启用 { $plugin } 中的工具“{ $tool }”吗？
ask_mark_read = 将 { $plugin } 中的工具“{ $tool }”标记为只读。工具不会先问你
    .alone = 将 { $plugin } 中的工具“{ $tool }”标记为只读吗？工具不会先问你。
ask_turn_on_and_mark_read = 重新启用 { $plugin } 中的工具“{ $tool }”，并标记为只读
    .alone = 重新启用 { $plugin } 中的工具“{ $tool }”，并标记为只读吗？
ask_remove_server = 移除 MCP 服务器“{ $plugin }”及为其授予的所有权限
    .alone = 移除 MCP 服务器“{ $plugin }”及为其授予的所有权限吗？
ask_take_back_tool = 撤销 { $fonso } 无需询问你即可使用 { $plugin } 中的工具“{ $tool }”的权限
    .alone = 撤销 { $fonso } 无需询问你即可使用 { $plugin } 中的工具“{ $tool }”的权限吗？
ask_take_back_email = 撤销 { $fonso } 无需询问你即可向 { $address } 发送邮件的权限
    .alone = 撤销 { $fonso } 无需询问你即可向 { $address } 发送邮件的权限吗？
ask_lift_deny = 再次允许 { $fonso } 使用 { $plugin } 中的工具“{ $tool }”。你之前禁止了这样做
    .alone = 再次允许 { $fonso } 使用 { $plugin } 中的工具“{ $tool }”吗？你之前禁止了这样做。
ask_lift_deny_email = 再次允许 { $fonso } 向 { $address } 发送邮件。你之前禁止了这样做
    .alone = 再次允许 { $fonso } 向 { $address } 发送邮件吗？你之前禁止了这样做。
ask_remove_unreadable = 移除一项“{ -service-connections }”未能读取的权限
    .alone = 移除一项“{ -service-connections }”未能读取的权限吗？
