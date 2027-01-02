agent_coordination_not_running = 请等待“智能体协调”启动
    .help = 然后重新选择项目的新文件夹。

agent_coordination_too_old = 请先更新“智能体协调”
    .help = 然后重新选择项目的新文件夹。

agents_and_projects_too_old = 请先更新“Fonso 与项目”
    .help = 然后重新选择项目的新文件夹。

fonsos_not_taken_over = 接管备份中的 Fonso
    .help = 备份中没有注明它来自哪台电脑，因此没有自动接管其中的 Fonso。你可以在“电脑”页面中接管。

connect_first = { $computer ->
        [missing] 请先将该电脑与你的另一台电脑连接
       *[other] 请先将该电脑与 { $computer } 连接
    }
    .help = { $computer ->
        [missing] 丢失的电脑曾与你的其他电脑保持同步。请把要恢复备份的电脑与其中一台连接，然后重新开始恢复。
       *[other] 丢失的电脑曾与你的其他电脑保持同步。请把要恢复备份的电脑与 { $computer } 连接，然后重新开始恢复。
    }
other_group = 无法将此备份恢复到已与其他电脑同步的电脑上。
    .help = 请换一台未与其他电脑同步的电脑来恢复此备份。
fonsos_waiting_for_fleet = 等到可以连上你的主电脑
    .help = 届时，丢失的电脑上的 Fonso 会自动回来。如果主电脑已关机，请将其开机。
projects_need_folder = { $projects ->
        [1] 为项目 { $projects } 选择文件夹
       *[other] 为以下项目分别选择文件夹：{ $projects }
    }
    .help = { $projects ->
        [1] { $computer ->
                [here] 这个项目的文件夹原来在丢失的电脑上。请在这台电脑上选择存放项目文件的文件夹。如果文件还不在这台电脑上，请先从你存放文件的地方取回。
                [unnamed] 这个项目的文件夹原来在丢失的电脑上。请在恢复这份备份的那台电脑上选择存放项目文件的文件夹。如果文件还不在那台电脑上，请先从你存放文件的地方取回。
               *[other] 这个项目的文件夹原来在丢失的电脑上。请在 { $computer } 上选择存放项目文件的文件夹。如果文件还不在那台电脑上，请先从你存放文件的地方取回。
            }
       *[other] { $computer ->
                [here] 这些项目的文件夹原来在丢失的电脑上。请在这台电脑上选择每个项目存放文件的文件夹。如果文件还不在这台电脑上，请先从你存放文件的地方取回。
                [unnamed] 这些项目的文件夹原来在丢失的电脑上。请在恢复这份备份的那台电脑上选择每个项目存放文件的文件夹。如果文件还不在那台电脑上，请先从你存放文件的地方取回。
               *[other] 这些项目的文件夹原来在丢失的电脑上。请在 { $computer } 上选择每个项目存放文件的文件夹。如果文件还不在那台电脑上，请先从你存放文件的地方取回。
            }
    }
recovery_open = 你的电脑还在汇总适用于你所有电脑的权限，因此暂时无法选择新的主电脑。尚未完成汇总的电脑：{ $computers }。
    .help = 请等待汇总完成，然后选择新的主电脑。
move_part_not_on_target = 这个 Fonso 需要的“{ $part }”在 { $computer } 上不可用。
    .help = 请在 { $computer } 上的 Alfonso 中确认这部分已安装并正在运行，然后重新迁移这个 Fonso。
name_taken_in_workspace = { $project ->
        [missing] 工作区“{ $workspace }”中已有名为 { $name } 的 Fonso。
       *[other] 工作区“{ $workspace }”的项目“{ $project }”中已有名为 { $name } 的 Fonso。
    }
    .help = 你要移动的项目中也有同名的 Fonso。请为其中一个改名，然后再移动项目。
reports_across_workspaces = { $workspace ->
        [missing] { $fonso } 向 { $supervisor } 汇报，但 { $supervisor } 不会随项目一起移动。
       *[other] { $fonso } 向 { $supervisor } 汇报，但 { $supervisor } 会留在工作区“{ $workspace }”中。
    }
    .help = 这两个 Fonso 必须在同一个工作区。请更改 { $fonso } 的汇报对象，然后再移动项目。
more_reports_across_workspaces = { $count ->
        [0] 还有其他 Fonso 的汇报对象不会随项目一起移动。
       *[other] 还有 { $count } 个 Fonso 的汇报对象不会随项目一起移动。
    }
computer_removed = { $computer ->
        [here] 这台电脑已从你的账户中移除，因此它的 Fonso 暂时不在这里工作。
        [unnamed] 那台电脑已从你的账户中移除，因此它的 Fonso 暂时不在那里工作。
       *[other] { $computer } 已从你的账户中移除，因此它的 Fonso 暂时不在那里工作。
    }
    .help = { $computer ->
        [here] 它们可能已经在你的另一台电脑上工作。如果你想让它们重新在这里工作，请在这台电脑上打开“电脑”页面并允许它们工作。
        [unnamed] 它们可能已经在你的另一台电脑上工作。如果你想让它们重新在那台电脑上工作，请在那里打开“电脑”页面并允许它们工作。
       *[other] 它们可能已经在你的另一台电脑上工作。如果你想让它们重新在 { $computer } 上工作，请在那里打开“电脑”页面并允许它们工作。
    }
rest_changed = { $computer ->
        [here] 你打开“电脑”页面之后，这台电脑的情况发生了变化。
        [unnamed] 你打开“电脑”页面之后，那台电脑的情况发生了变化。
       *[other] 你打开“电脑”页面之后，{ $computer } 的情况发生了变化。
    }
    .help = { $computer ->
        [here] 请重新打开“电脑”页面，查看 Fonso 是否仍不能在这里工作。如果是，你可以允许它们重新在这里工作。
        [unnamed] 请在那台电脑上重新打开“电脑”页面，查看 Fonso 是否仍不能在那里工作。如果是，你可以允许它们重新在那里工作。
       *[other] 请在 { $computer } 上重新打开“电脑”页面，查看 Fonso 是否仍不能在那里工作。如果是，你可以允许它们重新在那里工作。
    }
not_resting = { $computer ->
        [here] Fonso 已经可以在这台电脑上工作。
        [unnamed] Fonso 已经可以在那台电脑上工作。
       *[other] Fonso 已经可以在 { $computer } 上工作。
    }
    .help = { $computer ->
        [here] 你不需要再次允许它们在这里工作。
        [unnamed] 你不需要再次允许它们在那里工作。
       *[other] 你不需要再次允许它们在那里工作。
    }
join_residence_unknown = { $computer ->
        [here] 这台电脑无法与你的其他电脑同步，因为不知道以下 Fonso 在哪台电脑上工作：{ $fonsos }。
        [unnamed] 那台电脑无法与你的其他电脑同步，因为不知道以下 Fonso 在哪台电脑上工作：{ $fonsos }。
       *[other] { $computer } 无法与你的其他电脑同步，因为不知道以下 Fonso 在哪台电脑上工作：{ $fonsos }。
    }
    .help = { $computer ->
        [here] 这台电脑以前的主电脑可能知道，但现在无法连接到它。如果你还有那台主电脑，请将其开机，然后重试。
        [unnamed] 那台电脑以前的主电脑可能知道，但现在无法连接到它。如果你还有那台主电脑，请将其开机，然后重试。
       *[other] { $computer } 以前的主电脑可能知道，但现在无法连接到它。如果你还有那台主电脑，请将其开机，然后重试。
    }
shared_list_not_reached = { $computer ->
        [here] 这台电脑上关于 Fonso 和项目的数据是从另一台电脑复制来的。这些数据暂时无法使用，因为曾与它们保持同步的电脑都无法连接。
        [unnamed] 那台电脑上关于 Fonso 和项目的数据是从另一台电脑复制来的。这些数据暂时无法使用，因为曾与它们保持同步的电脑都无法连接。
       *[other] { $computer } 上关于 Fonso 和项目的数据是从另一台电脑复制来的。这些数据暂时无法使用，因为曾与它们保持同步的电脑都无法连接。
    }
    .help = { $computer ->
        [here] 请将其中一台开机，并确保它已与这台电脑连接。没有做任何更改。
        [unnamed] 请将其中一台开机，并确保它已与存有复制数据的那台电脑连接。没有做任何更改。
       *[other] 请将其中一台开机，并确保它已与 { $computer } 连接。没有做任何更改。
    }
theme_not_listed = 目录中目前没有提供这个主题。
    .help = 请选择其他主题，或稍后重试。
package_removed = CortexKit 已将这个主题的这一版从目录中移除。
    .help = 请选择其他版本或其他主题。
version_withdrawn = 发布者不再提供这个主题的这一版。
    .help = 请选择其他版本或其他主题。
theme_service_unreachable = 目前无法连接目录。
    .help = 请检查网络连接，然后重试。
theme_disk_full = { $computer ->
        [here] 这台电脑的可用空间不足，放不下这个主题。
        [unnamed] 那台电脑的可用空间不足，放不下这个主题。
       *[other] { $computer } 的可用空间不足，放不下这个主题。
    }
    .help = 请腾出一些空间，然后重试。
theme_package_broken = 这个主题的文件有问题，因此没有使用这个主题。
    .help = 请稍后重试，或选择其他主题。
theme_changed = 这个主题在打开过程中更新了。
    .help = 请重新打开。
ask_create_project = 要在“{ $computer }”上创建项目“{ $name }”吗？
ask_create_project_in = 要在“{ $computer }”上的工作区“{ $workspace }”中创建项目“{ $name }”吗？
ask_create_project_and_workspace = 要在“{ $computer }”上新建工作区“{ $workspace }”，并在其中创建项目“{ $name }”吗？
ask_create_workspace = 要在“{ $computer }”上创建工作区“{ $name }”吗？
ask_move_project_to_workspace = 要在“{ $computer }”上将项目“{ $name }”移到工作区“{ $workspace }”吗？
ask_move_project_and_end_links = 要在“{ $computer }”上将项目“{ $name }”移到工作区“{ $workspace }”吗？{ $fonso_2 ->
        [missing] { $report_workspace ->
                [missing] { $more ->
                        [missing] 之后“{ $fonso }”改为向你汇报，不再向“{ $supervisor }”汇报。
                       *[other] 之后“{ $fonso }”改为向你汇报，不再向“{ $supervisor }”汇报。另有 { $more } 个 Fonso 也改为向你汇报。
                    }
               *[other] { $more ->
                        [missing] 之后“{ $fonso }”改为向你汇报，不再向“{ $supervisor }”（“{ $report_workspace }”）汇报。
                       *[other] 之后“{ $fonso }”改为向你汇报，不再向“{ $supervisor }”（“{ $report_workspace }”）汇报。另有 { $more } 个 Fonso 也改为向你汇报。
                    }
            }
       *[other] { $supervisor_2 ->
                [missing] 之后“{ $fonso }”不再向“{ $supervisor }”汇报，“{ $fonso_2 }”不再向另一个 Fonso 汇报，都改向你汇报。
               *[other] { $report_workspace ->
                        [missing] { $report_workspace_2 ->
                                [missing] { $more ->
                                        [missing] 之后“{ $fonso }”不再向“{ $supervisor }”汇报，“{ $fonso_2 }”不再向“{ $supervisor_2 }”汇报，都改为向你汇报。
                                       *[other] 之后“{ $fonso }”不再向“{ $supervisor }”汇报，“{ $fonso_2 }”不再向“{ $supervisor_2 }”汇报，都改为向你汇报。另有 { $more } 个 Fonso 也改为向你汇报。
                                    }
                               *[other] { $more ->
                                        [missing] 之后“{ $fonso }”不再向“{ $supervisor }”汇报，“{ $fonso_2 }”不再向“{ $supervisor_2 }”（“{ $report_workspace_2 }”）汇报，都改为向你汇报。
                                       *[other] 之后“{ $fonso }”不再向“{ $supervisor }”汇报，“{ $fonso_2 }”不再向“{ $supervisor_2 }”（“{ $report_workspace_2 }”）汇报，都改为向你汇报。另有 { $more } 个 Fonso 也改为向你汇报。
                                    }
                            }
                       *[other] { $report_workspace_2 ->
                                [missing] { $more ->
                                        [missing] 之后“{ $fonso }”不再向“{ $supervisor }”（“{ $report_workspace }”）汇报，“{ $fonso_2 }”不再向“{ $supervisor_2 }”汇报，都改为向你汇报。
                                       *[other] 之后“{ $fonso }”不再向“{ $supervisor }”（“{ $report_workspace }”）汇报，“{ $fonso_2 }”不再向“{ $supervisor_2 }”汇报，都改为向你汇报。另有 { $more } 个 Fonso 也改为向你汇报。
                                    }
                               *[other] { $more ->
                                        [missing] 之后“{ $fonso }”不再向“{ $supervisor }”（“{ $report_workspace }”）汇报，“{ $fonso_2 }”不再向“{ $supervisor_2 }”（“{ $report_workspace_2 }”）汇报，都改为向你汇报。
                                       *[other] 之后“{ $fonso }”不再向“{ $supervisor }”（“{ $report_workspace }”）汇报，“{ $fonso_2 }”不再向“{ $supervisor_2 }”（“{ $report_workspace_2 }”）汇报，都改为向你汇报。另有 { $more } 个 Fonso 也改为向你汇报。
                                    }
                            }
                    }
            }
    }
ask_mail_assign = 要允许“{ $fonso }”在“{ $computer }”上读取发送到“{ $address }”的邮件吗？
ask_mail_assign_and_limit = 要允许“{ $fonso }”在“{ $computer }”上读取发送到“{ $address }”的邮件，并收回它在所有电脑上读取其他邮件的权限吗？
ask_mail_move = 要在“{ $computer }”上将发往“{ $address }”的邮件重新分配给“{ $fonso }”吗？
ask_mail_move_and_limit = 要在“{ $computer }”上将发往“{ $address }”的邮件重新分配给“{ $fonso }”，并收回它在所有电脑上读取其他邮件的权限吗？
ask_mail_widen = 要允许“{ $fonso }”在“{ $computer }”上读取发往“{ $address }”但它目前无法读取的邮件吗？
ask_mail_lift_limit = 要让“{ $fonso }”在允许这样做的每台电脑上再次通过 Gmail 和 Apple Mail 访问所有邮件吗？
ask_mail_end_all_and_lift = 要重新允许“{ $fonso }”读取它有权访问的所有邮件吗？之后它不再负责“{ $addresses }”。

always_approve_for_workspace = 始终允许向此工作区添加项目
approve_once = 允许一次
approve_outside_publishers_here = 如果你允许，这台电脑也会信任此处列出的外部发布者，仅限本次安装。
approve_project_folder_here = 添加后，这台电脑上的所有 Fonso 都可以使用该项目的文件夹。
catalog_kind = { $kind ->
    [ability] 能力
    [flow] 自动化
    [memory_profile] 记忆配置
    [persona] 角色设定
    [plugin] 插件
    [role] 角色
   *[skill] 技能
}
catalog_module_kind = { $kind ->
    [ability] 能力（{ $name }）
    [flow] 自动化（{ $name }）
    [memory_profile] 记忆配置（{ $name }）
    [persona] 角色设定（{ $name }）
    [plugin] 插件（{ $name }）
    [role] 角色（{ $name }）
   *[skill] 技能（{ $name }）
}
create_workspace_prompt = { $caller } 想创建工作区“{ $target }”。
create_workspace_title = { $caller }：创建工作区 { $target }
deny = 不允许
github_skill_commit = 提交：{ $commit }
github_skill_hash = SHA-256：{ $hash }
github_skill_label = GitHub 技能（{ -fonsos-and-projects }）
github_skill_not_checked = 来自 GitHub。CortexKit 不会检查它，也无法将其撤回。
install_has_unapproved_publisher = 其中包含一个外部发布者提供的软件包，你还没有批准该发布者。
install_packages_prompt = { $caller } 想安装 { $target }。
install_packages_title = { $caller }：安装 { $target }
outside_publisher = 外部发布者
project_kind = 项目类型
register_project_prompt = { $caller } 想添加项目“{ $target }”。
register_project_title = { $caller }：添加项目 { $target }
trust_publisher_for_install = 安装并仅在本次安装中信任此发布者
