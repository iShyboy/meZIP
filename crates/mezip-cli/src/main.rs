use mezip_core as core;
use std::path::PathBuf;

fn usage() -> ! {
    eprintln!("meZip (Rust, phase 1)\n  mezip l <archive>\n  mezip x <archive> [dest]\n  mezip a <archive.zip|.zst> <files/dirs...>");
    std::process::exit(2)
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let r: core::Result<()> = (|| match a.first().map(String::as_str) {
        Some("l") if a.len() == 2 => {
            for e in core::list(&PathBuf::from(&a[1]))? {
                println!("{:>12} {:>12}  {}{}", e.size, e.packed, e.name, if e.is_dir { "/" } else { "" });
            }
            Ok(())
        }
        Some("x") if a.len() >= 2 => {
            let d = a.get(2).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
            println!("extracted {} file(s)", core::extract(&PathBuf::from(&a[1]), &d)?);
            Ok(())
        }
        Some("a") if a.len() >= 3 => {
            let ins: Vec<PathBuf> = a[2..].iter().map(PathBuf::from).collect();
            println!("added {} file(s)", core::create(&PathBuf::from(&a[1]), &ins)?);
            Ok(())
        }
        _ => usage(),
    })();
    if let Err(e) = r { eprintln!("error: {e}"); std::process::exit(1); }
}
