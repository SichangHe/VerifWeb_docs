// Appended to base/src/sheet_data/test.rs by `run_tests.sh`: the row types are private.
#[test]
fn row_type_sizes() {
    println!("size_of::<Row>() = {}", std::mem::size_of::<Row>());
    println!("size_of::<SheetData>() = {}", std::mem::size_of::<SheetData>());
    println!("size_of::<Cell>() = {}", std::mem::size_of::<Cell>());
}
