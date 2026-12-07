fn main() {
    for path in std::env::args().skip(1) {
        let source = std::fs::read_to_string(&path).expect("read");
        match naga::front::wgsl::parse_str(&source) {
            Ok(module) => {
                let mut validator = naga::valid::Validator::new(
                    naga::valid::ValidationFlags::all(),
                    naga::valid::Capabilities::all(),
                );
                match validator.validate(&module) {
                    Ok(_) => println!("WGSL OK: {path}"),
                    Err(e) => println!("WGSL VALIDATION ERROR {path}: {e}"),
                }
            }
            Err(e) => println!("WGSL PARSE ERROR {path}: {e}"),
        }
    }
}
