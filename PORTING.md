# meZip -> Rust: plano de migração gradual

O meZip (C++) continua sendo o produto. Este repositório recebe módulos portados aos poucos.

## Fase 1 (feita) — `mezip-core` + CLI
- Detecção de formato por assinatura, listar/extrair/criar zip e zst, proteção contra zip-slip.

## Fase 2 — formatos simples
tar, gzip, xz, bzip2 (crates `tar`, `flate2`, `xz2`/`lzma-rs`, `bzip2`), 7z via `sevenz-rust`.

## Fase 3 — ponte FFI com o C++
Compilar `mezip-core` como `staticlib` (cbindgen) e chamar a partir do 7zFM em C++,
substituindo módulos um a um (ex.: sniff de formato, MeUi/thumbnails).

## Fase 4 — GUI
Nova interface (egui ou windows-rs) reproduzindo toolbar, árvore, preview e thumbnails.

## Fase 5 — codecs e formatos restantes (LZMA2/PPMd/BCJ, RAR só leitura, etc.)
Regra: cada fase só entra com testes comparando a saída com o 7-Zip original.
