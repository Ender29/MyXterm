//! A small test catalog (Russian slot), so these tests never depend on what the real catalogs hold.

use myxterm_l10n::{Entry, Forms, Lang, Table, TableSet, key};

const fn empty() -> Table {
    Table {
        offered: false,
        approved_by: "",
        keys: &[],
        entries: &[],
    }
}

pub const PLAIN: &str = "Anything still running there stops.";
pub const PLAIN_RU: &str = "Всё, что там ещё выполняется, будет остановлено.";
pub const HOST: &str = "Close \u{201c}{host}\u{201d}?";
pub const HOST_RU: &str = "Закрыть «{host}»?";
pub const ONE: &str = "{n} line";
pub const OTHER: &str = "{n} lines";
pub const SAFE: &str = "The host key changed.";
pub const SAFE_RU: &str = "Ключ хоста изменился.";
pub const REVIEWED: &str = "Paste anyway";
pub const REVIEWED_RU: &str = "Всё равно вставить";
pub const BUTTON: &str = "Disconnect";
pub const BUTTON_RU: &str = "Отключить";

/// Keys sorted by value (the build sorts them; here the test does).
const KEYS: [(u64, usize); 6] = sort([
    (key("", "", PLAIN), 0),
    (key("", "", HOST), 1),
    (key("", ONE, OTHER), 2),
    (key("", "", SAFE), 3),
    (key("", "", REVIEWED), 4),
    (key("", "", BUTTON), 5),
]);

const fn sort(mut a: [(u64, usize); 6]) -> [(u64, usize); 6] {
    let mut i = 0;
    while i < a.len() {
        let mut j = i + 1;
        while j < a.len() {
            if a[j].0 < a[i].0 {
                let t = a[i];
                a[i] = a[j];
                a[j] = t;
            }
            j += 1;
        }
        i += 1;
    }
    a
}

const ENTRIES: [Entry; 6] = [
    Entry {
        reviewed: false,
        forms: Forms::Text(PLAIN_RU),
    },
    Entry {
        reviewed: false,
        forms: Forms::Text(HOST_RU),
    },
    Entry {
        reviewed: false,
        forms: Forms::Plural(["{n} строка", "{n} строки", "{n} строк", ""]),
    },
    Entry {
        reviewed: false,
        forms: Forms::Text(SAFE_RU),
    },
    Entry {
        reviewed: true,
        forms: Forms::Text(REVIEWED_RU),
    },
    Entry {
        reviewed: false,
        forms: Forms::Text(BUTTON_RU),
    },
];

static SORTED_KEYS: [u64; 6] = [
    KEYS[0].0, KEYS[1].0, KEYS[2].0, KEYS[3].0, KEYS[4].0, KEYS[5].0,
];
static SORTED: [Entry; 6] = [
    pick(KEYS[0].1),
    pick(KEYS[1].1),
    pick(KEYS[2].1),
    pick(KEYS[3].1),
    pick(KEYS[4].1),
    pick(KEYS[5].1),
];

const fn pick(i: usize) -> Entry {
    match ENTRIES[i].forms {
        Forms::Text(t) => Entry {
            reviewed: ENTRIES[i].reviewed,
            forms: Forms::Text(t),
        },
        Forms::Plural(p) => Entry {
            reviewed: ENTRIES[i].reviewed,
            forms: Forms::Plural(p),
        },
    }
}

pub static FIXTURE: TableSet = TableSet {
    tables: [
        empty(),
        empty(),
        empty(),
        empty(),
        empty(),
        Table {
            offered: true,
            approved_by: "",
            keys: &SORTED_KEYS,
            entries: &SORTED,
        },
        empty(),
        empty(),
    ],
};

/// Every test starts here: the process uses the fixture tables and stays English outside `with_lang`.
pub fn use_fixture() {
    myxterm_l10n::install_with(Lang::En, &FIXTURE);
}
