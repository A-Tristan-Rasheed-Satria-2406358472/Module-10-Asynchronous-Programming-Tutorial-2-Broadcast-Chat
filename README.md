# Tutorial 2 Reflection Notes - Broadcast Chat (Async + WebSocket)

## (1) What is this broadcast chat application?

Broadcast chat ini adalah aplikasi chat sederhana berbasis WebSocket, di mana:

- Semua client terhubung ke satu server.
- Setiap pesan dari satu client dikirim ke server.
- Server melakukan broadcast pesan itu ke semua client yang sedang terhubung.

Konsep async dipakai karena server dan client harus bisa mengerjakan beberapa hal sekaligus tanpa blocking:

- Server: menerima pesan dari client + mengirim broadcast ke client.
- Client: membaca input keyboard + menerima pesan dari server.

## (2) Why async is suitable here?

Async cocok untuk chat real-time karena komunikasi network dan input/output bersifat menunggu (I/O bound).

Kalau dibuat blocking biasa, satu proses bisa berhenti menunggu input sehingga proses lain tertunda.
Dengan `tokio::select!`, dua task bisa diproses secara konkuren dalam satu loop.

## (3) How to run

### A. Jalankan server

```bash
cargo run --bin server
```

Output yang diharapkan:

```text
listening on port 2000
```

### B. Jalankan 3 client (di 3 terminal terpisah)

```bash
cargo run --bin client
```

Output awal:

```text
Connected to chat server. Type a message and press Enter.
```

### C. kirim pesan

- Di client 1 ketik: `Halo dari client 1`
- Di client 2 ketik: `Halo dari client 2`
- Di client 3 ketik: `Halo dari client 3`

Semua client akan menerima broadcast, misalnya:

```text
[127.0.0.1:xxxxx] Halo dari client 1
[127.0.0.1:yyyyy] Halo dari client 2
[127.0.0.1:zzzzz] Halo dari client 3
```

## (4) What happens when typing text in clients?

Saat satu client menekan Enter:

1. Client mengirim text ke server lewat WebSocket.
2. Server menerima text dan memasukkannya ke channel broadcast (`tokio::sync::broadcast`).
3. Semua koneksi client yang subscribe channel itu menerima pesan yang sama.
4. Masing-masing client menampilkan pesan ke console.

Jadi efeknya seperti chat room: satu kirim, semua lihat.

## (5) Screenshot hasil percobaan

![Broadcast Chat Run](pics/2-1.png)
