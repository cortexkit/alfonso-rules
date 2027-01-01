start = 聘用 Fonso…
start_detail = 先选工作区和项目，再聘用 Fonso
create = 创建
new_fonso = 聘用 Fonso
choose_folder = 选择项目文件夹
pick = 选择
back = 返回
made_new = { $name }（新）

pick_workspace = 选择工作区，或输入新工作区的名称
pick_project = 选择项目，或输入新项目的名称
pick_listed_workspace = 选择工作区
pick_listed_project = 选择项目
which_workspace = { $project ->
    [unnamed] 要把这个项目放进哪个工作区？
   *[other] 要把 { $project } 放进哪个工作区？
}
reading_workspaces = 正在加载工作区…
workspaces_unread = 暂时无法加载工作区。
reading_projects = 正在加载项目…
projects_unread = 暂时无法加载项目。

no_workspace = 无工作区
unnamed_workspace = 未命名的工作区
unnamed_project = 未命名的项目
project_count = { NUMBER($count) } 个项目
fonso_count = { NUMBER($count) } 个 Fonso
counts = { $projects } · { $fonsos }
known_by = { $names } · { $counts }
new_workspace = 新建工作区…
type_name = 输入名称
create_workspace = 创建工作区“{ $name }”
first_project_next = 接下来为新工作区创建第一个项目
first_project_is = { $project ->
    [unnamed] 此项目将成为新工作区的第一个项目
   *[other] 首个项目：{ $project }
}

no_project = 无项目
no_project_detail = 用于不属于任何项目的工作
no_project_search = 没有
projects = 项目
other_projects = 其他项目
becomes_head = 暂无负责人，将由新 Fonso 负责
joins_head = { $head ->
    [unnamed] 新 Fonso 将向项目负责人汇报
   *[other] 新 Fonso 将向 { $head } 汇报
}
in_workspace = { $workspace ->
    [missing] 无工作区
   *[other] 工作区：{ $workspace }
}
in_workspace_becomes_head = { $workspace ->
    [missing] 无工作区 · 暂无负责人，将由新 Fonso 负责
   *[other] 工作区：{ $workspace } · 暂无负责人，将由新 Fonso 负责
}
in_workspace_joins_head = { $workspace ->
    [missing] { $head ->
        [unnamed] 无工作区 · 新 Fonso 将向项目负责人汇报
       *[other] 无工作区 · 新 Fonso 将向 { $head } 汇报
    }
   *[other] { $head ->
        [unnamed] 工作区：{ $workspace } · 新 Fonso 将向项目负责人汇报
       *[other] 工作区：{ $workspace } · 新 Fonso 将向 { $head } 汇报
    }
}
from_folder = 从文件夹新建项目…
opens_folder_picker = 打开文件夹选择器
without_folder = 新建不带文件夹的项目…
new_project = 新建项目…
create_project = 创建项目“{ $name }”
without_folder_detail = 没有文件夹：用于不涉及代码或文件的工作
workspace = 工作区
workspace_head = { $workspace ->
    [unnamed] 工作区的负责人
   *[other] { $workspace } 工作区的负责人
}
leads = { $workspace ->
    [unnamed] 负责这个工作区中的所有项目，向你汇报
   *[other] 负责 { $workspace } 中的所有项目，向你汇报
}

another_computer = 在另一台电脑上…
project_on_computer = 先在 { $computer } 上创建项目
project_on_other_computers = 先在你的其他电脑中的任意一台上创建项目
another_computer_search = 服务器

own_project = { $name } 将拥有自己的同名项目。
own_project_unnamed = 新 Fonso 将拥有自己的同名项目。
making_project = 正在创建项目…
making_both = 正在创建工作区和项目…
project_taken = 已有名为“{ $name }”的项目。请选择该项目，或使用其他名称。
workspace_taken = 已有名为“{ $name }”的工作区。请选择该工作区，或使用其他名称。
no_project_taken = 已有名为“{ $name }”的项目。请给 Fonso 换一个名字，或选择一个项目。
no_project_too_long = 项目名称最多 { $count } 个字符。请给 Fonso 换一个更短的名字，或选择一个项目。
workspace_gone = 此工作区已不存在。请选择其他工作区。
name_characters = 这个名称包含无法使用的字符。
maybe_made = 目前无法确定项目是否已创建。请再试一次，不会重复创建项目。
not_made = 未能验证你的身份。没有创建任何项目或工作区。
made_not_hired = 项目“{ $name }”已创建，但还没有聘用 Fonso。
