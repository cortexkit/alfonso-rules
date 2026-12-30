# The app’s own words on a card that asks whether a Fonso may read or change a file. The person can choose there for which folder a lasting
# yes counts: they see the path of the file, tap one of its folders, and read below it what a yes covers. The yes lasts until they take it
# back, and it always counts for everything in the folder, with all folders inside it. So never make a sentence sound smaller, shorter or
# more harmless than the English does.

# Button, below the path on a phone. It allows it for good, for the chosen folder. $folder is only the name of that folder, as the person or a
# program has written it. It can be long, have spaces, or be in another language, so nothing can be added to it.
allow_in = Always allow in { $folder }

# Sentence, below the path. The chosen folder isn't the suggested one, and neither the project nor the folder of the file. $folder is only its name.
covers_everything = Covers everything in { $folder }.

# Sentence, below the path. The same for the folder that was chosen when the card appeared.
covers_everything_suggested = Covers everything in { $folder } (suggested).

# Sentence, below the path. The chosen folder is exactly the one in which the file lies. “Only” is about the folder: everything in it is covered,
# not just this file.
covers_file_folder = Covers only the folder of this file.

# Sentence, below the path. The same if this is the folder that was chosen when the card appeared.
covers_file_folder_suggested = Covers only the folder of this file (suggested).

# Sentence, below the path. The chosen folder lies inside the project, and the suggestion was the whole project.
covers_project_folder = Covers this folder of the project.

# Sentence, below the path, when the card appears. The suggestion is the whole project in which the file lies.
covers_project_suggested = Covers this project (suggested).

# Title above the path of folders, which stands below it and not behind it. The person allows for good that everything in the chosen folder can be
# changed, which is also to add and to delete.
title_changes = Always allow changes in

# Title above the path of folders, which stands below it and not behind it. The person allows for good that everything in the chosen folder can be
# read.
title_reading = Always allow reading in
