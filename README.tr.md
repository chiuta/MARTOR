# MARTOR — Adli web yakalama: özetler, imzalar ve güvenilir zaman damgalarıyla WARC/WACZ, çevrimdışı doğrulanabilir.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · **Türkçe** · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Sürüm: 0.1.0-alpha.1 · Son güncelleme: 2026-11-22

🌐 https://martor.chiuta.ro

## Durum

Erken iskelet (alfa öncesi): çalışma alanı derleniyor ve testler CI'da geçiyor. Planlanan her özellik `docs/issues/` içinde açık bir görevdir.

## Planlanan kapsam

- Bir HTTPS yakalaması için, yük ve blok özetleriyle (SHA-256) WARC 1.1 istek/yanıt kayıtları.
- WACZ 1.1.1 paketleme: `datapackage.json`, `pages.jsonl` ve bir CDXJ dizini.
- Yerel bir Ed25519 anahtarıyla imzalama (WACZ-Auth) ve yapılandırılabilir bir TSA'dan RFC 3161 güvenilir zaman damgaları.
- `martor verify FILE.wacz`: net çıkış kodlarına sahip, kurcalama test takımıyla desteklenen çevrimdışı doğrulayıcı.
- Alt kaynak yakalama (CSS, görseller, srcset) ve isteğe bağlı olarak DevTools protokolü üzerinden tarayıcı yakalama.

Bunların hiçbiri henüz uygulanmadı: her madde `docs/issues/` içinde açık bir görevdir.

## Derleme ve test

```bash
cargo test --workspace
cargo run -p martor-cli -- sha256 Cargo.toml
```

## Katkıda bulunun

`CONTRIBUTING.md` dosyasını okuyun, `docs/issues/` içinden `good first issue` etiketli bir görev seçin ve bir pull request açın. Hiçbir katkı küçük değildir: bir tablo satırı, bir test ya da bir çeviri de sayılır.

## Bağımsız uygulama

Kamuya açık şartnamelerden ve ders kitaplarından yazılmıştır; hiçbir üçüncü taraf kaynak kodu kopyalanmamıştır (bkz. `CLEANROOM.md`).

## Lisans

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Destek

Trade-free: izleme yok, reklam yok. Faydalı bulduysanız yazara destek olabilirsiniz: https://buymeacoffee.com/echo.of.the.strings
