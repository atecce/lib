//! xlsx_peek FILE [ROWS]: each sheet's name, size and first rows.
use calamine::{open_workbook_auto, Reader};
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let rows: usize = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(4);
    let mut wb = open_workbook_auto(&args[1]).expect("open");
    for name in wb.sheet_names().to_owned() {
        let r = wb.worksheet_range(&name).expect("sheet");
        println!("== {name} {:?}", r.get_size());
        for row in r.rows().take(rows) {
            println!("  {}", row.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(" | "));
        }
    }
}
