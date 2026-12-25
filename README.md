# mazegen

Pembuat dan pemecah labirin ASCII berbasis Rust murni tanpa dependensi eksternal.

## Fitur
- Dua algoritma generator: **DFS Backtracking** (`dfs`) dan **Binary Tree** (`bintree`).
- Hasil deterministik berbasis **seed**.
- Pemecah jalur terpendek otomatis menggunakan **BFS** (`S` ke `E` ditandai `.`).
- Tampilan **ASCII** rapi.

## Cara Instal
Pastikan Rust (Cargo) sudah terpasang.

```bash
cd 24-mazegen
cargo build --release
```

## Contoh Pakai
```bash
cargo run -- 10 6 dfs 42
cargo run -- 10 6 bintree 7
```

Menjalankan unit test:
```bash
cargo test
```
