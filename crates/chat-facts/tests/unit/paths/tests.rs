use super::*;

#[test]
fn two_paths_are_the_same_by_the_rules_of_their_own_system() {
    for (a, b, is) in [
        ("/Work", "/Work/", true),
        ("/Work", "/work", false),
        ("/Work", "/Work/garden", false),
        ("C:\\Work\\garden", "c:/work/garden/", true),
        ("C:\\Work", "D:\\Work", false),
        ("\\\\server\\share", "\\\\SERVER\\share", true),
        ("/Work", "C:\\Work", false),
        ("garden", "garden", true),
        ("garden", "Garden", false),
    ] {
        assert_eq!(same(a, b), is, "{a} and {b}");
        assert_eq!(same(b, a), is, "{b} and {a}");
    }
}

#[test]
fn a_path_is_absolute_by_the_rules_of_the_system_it_is_from() {
    for (path, is) in [
        ("/home/ada", Some(Root::Unix)),
        ("C:\\Users\\ada", Some(Root::Drive)),
        ("c:/home/ada", Some(Root::Drive)),
        ("\\\\server\\share", Some(Root::Share)),
        ("\\\\server\\share\\a.txt", Some(Root::Share)),
        ("C:", None),
        ("C:report.txt", None),
        ("\\\\server", None),
        ("\\\\\\share", None),
        ("\\Users\\ada", None),
        ("src/main.rs", None),
        ("~/notes", None),
        ("", None),
    ] {
        assert_eq!(root(path), is, "{path}");
    }
}

#[test]
fn a_folder_holds_what_lies_in_it_on_its_own_system() {
    for (folder, path, depth) in [
        ("/Work", "/Work/garden", Some(1)),
        ("/Work/", "/Work", Some(1)),
        ("/", "/Work", Some(0)),
        ("/Work", "/Workshop", None),
        ("/Work", "/work", None),
        ("/Work/garden", "/Work", None),
        ("C:\\Work", "c:\\work\\garden", Some(2)),
        ("C:\\Work", "C:/Work/garden", Some(2)),
        ("C:\\Work", "D:\\Work", None),
        ("\\\\server\\share", "\\\\server\\share\\garden", Some(2)),
        ("\\\\server\\share", "/server/share/garden", None),
        ("Work", "Work/garden", None),
    ] {
        assert_eq!(depth_of(folder, path), depth, "{path} in {folder}");
    }
}

#[test]
fn a_path_from_any_system_is_split_before_its_last_part() {
    for (path, folder, name) in [
        ("/home/ada/a.txt", Some("/home/ada"), "a.txt"),
        ("/a.txt", Some("/"), "a.txt"),
        ("/odd/na\\me", Some("/odd"), "na\\me"),
        ("C:\\Users\\ada\\a.txt", Some("C:\\Users\\ada"), "a.txt"),
        ("C:\\a.txt", Some("C:\\"), "a.txt"),
        ("C:/Work/a.txt", Some("C:/Work"), "a.txt"),
        (
            "\\\\server\\share\\a.txt",
            Some("\\\\server\\share"),
            "a.txt",
        ),
        ("src\\main.rs", Some("src"), "main.rs"),
        ("src/main.rs", Some("src"), "main.rs"),
        ("main.rs", None, "main.rs"),
        ("src/", None, "src/"),
        ("C:\\", None, "C:\\"),
        ("/", None, "/"),
        ("\\\\server", None, "\\\\server"),
        ("\\\\server\\share", None, "\\\\server\\share"),
        ("", None, ""),
    ] {
        assert_eq!(split(path), (folder, name), "{path}");
    }
}
