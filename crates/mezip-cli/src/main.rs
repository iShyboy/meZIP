use mezip_core as core;
use std::path::PathBuf;

fn usage() -> ! {
    eprintln!("meZip (Rust, phase 1)\n  mezip l <archive>\n  mezip x <archive> [dest]\n  mezip a <archive.zip|.zst> <files/dirs...>");
    std::process::exit(2)
}

fn pause() {
    eprintln!("\nPressione Enter para fechar...");
    let mut s = String::new();
    let _ = std::io::stdin().read_line(&mut s);
}

fn main() {
    let mut a: Vec<String> = std::env::args().skip(1).collect();
    // Duplo clique (sem argumentos): mostra ajuda e espera.
    if a.is_empty() {
        eprintln!("meZip (Rust, fase 1)  -  programa de linha de comando.\nAbra o Prompt de Comando nesta pasta, ou arraste um .zip/.zst para cima do mezip.exe.\n\n  mezip l <arquivo>            listar\n  mezip x <arquivo> [destino]  extrair\n  mezip a <saida.zip|.zst> <arquivos...>  criar");
        pause();
        return;
    }
    // Arrastar um arquivo para o .exe: lista o conteudo e extrai ao lado, em <nome>_extraido.
    let dropped = a.len() == 1 && std::path::Path::new(&a[0]).is_file();
    if dropped {
        let f = a[0].clone();
        let dest = format!("{f}_extraido");
        a = vec!["l".into(), f.clone()];
        let ok = core::list(&PathBuf::from(&f)).map(|v| {
            for e in v { println!("{:>12} {:>12}  {}", e.size, e.packed, e.name); }
        });
        match ok.and_then(|_| core::extract(&PathBuf::from(&f), &PathBuf::from(&dest))) {
            Ok(n) => println!("\nExtraidos {n} arquivo(s) para {dest}"),
            Err(e) => eprintln!("erro: {e}"),
        }
        pause();
        return;
    }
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
