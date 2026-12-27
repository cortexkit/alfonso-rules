//! How a real table is read is tested where tables are made, in `sentences-build`. Here is what a broken one does.

use sentences::{Filling, Language, Table};

#[test]
fn a_broken_table_says_nothing_and_never_ends_the_app() {
    let index = [0];
    let good = [
        0,
        3,
        7,
        0,
        3,
        5, // the entry "key" with a note, the command "words"
        0,
        3, // the link "key"
        14,
        0,
        0,
        0,
        0,
        0, // and with one English message
        2,
        1 << 28 | 5,
        3,
        0,
        0, // whose sentence is "words"
        2,
        1 << 28 | 3,
        0, // and whose form that stands alone is "key"
    ];
    let table = Table::new("keywords", &index, &good);
    let entry = table.find("key").unwrap();
    assert_eq!((entry.key(), entry.note()), ("key", 7));
    assert_eq!(entry.command(), Some("words"));
    assert_eq!(entry.link(), Some("key"));
    let said = entry.message(Language::French).unwrap().say(&[]).unwrap();
    assert_eq!(said.says.language, Language::English);
    assert_eq!(sentences::text(&said.says), "words");
    let alone = entry.message(Language::French).unwrap().alone(&[]).unwrap();
    assert_eq!(sentences::text(&alone.0), "key");
    assert!(table.find("kez").is_none());

    // Each number once as something else, and the list cut off everywhere.
    for at in 0..good.len() {
        for wrong in [0, 1, 9, 1 << 28, 2 << 28, 3 << 28 | 1 << 16, u32::MAX] {
            let mut code = good;
            code[at] = wrong;
            read_all(Table::new("keywords", &index, &code));
        }
        read_all(Table::new("keywords", &index, &good[..at]));
    }
    read_all(Table::new("é", &[u32::MAX, 0], &good));
}

fn read_all(table: Table<'_>) {
    table.size();
    table.find("key");
    for entry in table.entries() {
        entry.wants();
        entry.command();
        entry.link();
        for language in Language::ALL {
            if let Some(message) = entry.message(language) {
                message.say(&[]);
                message.alone(&[]);
                message.say(&[Some(Filling::count(1)), None]);
            }
        }
    }
}
