//! Regenerates `src/psl_table.rs` from `public_suffix_list.dat`.

#[path = "../tools/psl_table.rs"]
mod table_gen;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let dat = std::fs::read_to_string(dir.join("public_suffix_list.dat"))?;
    let source = table_gen::generate(&dat)?;
    std::fs::write(dir.join("src/psl_table.rs"), source)?;
    println!("wrote {}", dir.join("src/psl_table.rs").display());
    Ok(())
}
