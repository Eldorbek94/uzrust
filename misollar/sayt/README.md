# Mehmonlar daftari — uzrust'da veb-sayt

axum va tokio kutubxonalari bilan yozilgan kichik sayt. Unda uchta sahifa bor:

- `/` — xabarlar ro'yxati va xabar yozish formasi;
- `/haqida` — sayt haqida ma'lumot;
- `/api/xabarlar` — xabarlarni JSON ko'rinishida beradi.

```bash
uzrust ishga        # http://127.0.0.1:3000
PORT=8080 uzrust ishga
```

Fayllar:

- `src/asosiy.uzrs` — server va yo'nalishlar (routes).
- `src/malumot.uzrs` — xabarlarni saqlash (`Arc<Mutex<..>>`).
- `src/sahifalar.uzrs` — HTML sahifalar.
