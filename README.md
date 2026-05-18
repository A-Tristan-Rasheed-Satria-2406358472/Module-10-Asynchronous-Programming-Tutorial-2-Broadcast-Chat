# Tutorial 2 Reflection Notes - Broadcast Chat (Async + WebSocket)

## Reflection 2.1

### (1) What is this broadcast chat application?

Broadcast chat ini adalah aplikasi chat sederhana berbasis WebSocket, di mana:

- Semua client terhubung ke satu server.
- Setiap pesan dari satu client dikirim ke server.
- Server melakukan broadcast pesan itu ke semua client yang sedang terhubung.

Konsep async dipakai karena server dan client harus bisa mengerjakan beberapa hal sekaligus tanpa blocking:

- Server: menerima pesan dari client + mengirim broadcast ke client.
- Client: membaca input keyboard + menerima pesan dari server.

### (2) Why async is suitable here?

Async cocok untuk chat real-time karena komunikasi network dan input/output bersifat menunggu (I/O bound).

Kalau dibuat blocking biasa, satu proses bisa berhenti menunggu input sehingga proses lain tertunda.
Dengan `tokio::select!`, dua task bisa diproses secara konkuren dalam satu loop.

### (3) How to run

#### A. Jalankan server

```bash
cargo run --bin server
```

Output yang diharapkan:

```text
listening on port 8080
```

#### B. Jalankan 3 client (di 3 terminal terpisah)

```bash
cargo run --bin client
```

Output awal:

```text
Connected to chat server. Type a message and press Enter.
```

#### C. kirim pesan

- Di client 1 ketik: `Halo dari client 1`
- Di client 2 ketik: `Halo dari client 2`
- Di client 3 ketik: `Halo dari client 3`

Semua client akan menerima broadcast, misalnya:

```text
[127.0.0.1:xxxxx] Halo dari client 1
[127.0.0.1:yyyyy] Halo dari client 2
[127.0.0.1:zzzzz] Halo dari client 3
```

### (4) What happens when typing text in clients?

Saat satu client menekan Enter:

1. Client mengirim text ke server lewat WebSocket.
2. Server menerima text dan memasukkannya ke channel broadcast (`tokio::sync::broadcast`).
3. Semua koneksi client yang subscribe channel itu menerima pesan yang sama.
4. Masing-masing client menampilkan pesan ke console.

Jadi efeknya seperti chat room: satu kirim, semua lihat.

### (5) Screenshot hasil percobaan

![Broadcast Chat Run](pics/2-1.png)

## Reflection 2.2

### Modifying the websocket port to 8080

Pada tahap ini, port websocket diubah dari `2000` menjadi `8080`.

Karena ini adalah koneksi client-server, perubahan harus dilakukan di **dua sisi**:

1. **Server side**

- File: `src/bin/server.rs`
- Sebelumnya:
  - `TcpListener::bind("127.0.0.1:2000")`
  - `println!("listening on port 2000")`
- Diubah menjadi:
  - `TcpListener::bind("127.0.0.1:8080")`
  - `println!("listening on port 8080")`

2. **Client side**

- File: `src/bin/client.rs`
- Sebelumnya:
  - `ClientBuilder::from_uri(Uri::from_static("ws://127.0.0.1:2000"))`
- Diubah menjadi:
  - `ClientBuilder::from_uri(Uri::from_static("ws://127.0.0.1:8080"))`

### Is it using the same websocket protocol?

Protokolnya tetap sama yaitu **WebSocket dengan skema `ws://`**.
Yang berubah hanya nomor port (dari `2000` ke `8080`), bukan protokolnya.

Definisi protokol terlihat di sisi client pada URI:

- `ws://127.0.0.1:8080`

Bagian:

- `ws://` = websocket protocol
- `127.0.0.1` = host lokal
- `8080` = port websocket yang dipakai server dan client

### Re-test result

Setelah kedua sisi diubah ke port `8080`, aplikasi tetap berjalan normal:

- Server bisa listen di `127.0.0.1:8080`
- Client bisa connect ke `ws://127.0.0.1:8080`
- Pesan dari satu client tetap ter-broadcast ke semua client lain

### (5) Screenshot hasil percobaan

![Broadcast Chat Run 2](pics/2-2.png)

## Reflection 2.3

### Small changes: add sender information in client output

Pada bagian ini saya melakukan modifikasi kecil di sisi client supaya alur pengiriman pesan lebih mudah dipahami saat banyak terminal aktif.

Perubahan di client.rs:

1. Pesan dari server diparsing dari format broadcast `[{sender}] message`.
2. Client menampilkan ulang dengan format yang lebih jelas:
   - `From <ip:port>: <message>`
3. Tujuannya supaya informasi pengirim langsung terbaca tanpa format kurung siku mentah.

### Why I changed it

Alasan perubahan ini:

- Mempermudah tracing aliran message saat 3 client berjalan bersamaan.
- Membuat pembeda yang jelas antara pesan sendiri dan pesan dari client lain.
- Membantu verifikasi bahwa mekanisme broadcast berjalan benar (pesan dari satu client tersebar ke semua client).

### Screenshot hasil percobaan

![Broadcast Chat Run 3](pics/2-3.png)
