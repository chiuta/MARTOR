# MARTOR — Adliye web tutuvı: hash'ler, imzalar ve itimatlı vaqıt damğaları ile WARC/WACZ, oflayn tekşerilebilir.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · **Qırımtatarca** · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Versiya: 0.1.0-alpha.1 · Soñki yañartma: 2026-11-22

🌐 https://martor.chiuta.ro

## Alet

Erte iskelet (alfa aldı): çalışma alanı yığıla ve testler CI'de keçe. Planlanğan er bir imkân `docs/issues/` içinde açıq bir vazifedir.

## Planlanğan kenişlik

- Bir HTTPS tutuvı içün, yük ve blok digest'leri (SHA-256) ile WARC 1.1 istek/cevap yazıları.
- WACZ 1.1.1 paketlev: `datapackage.json`, `pages.jsonl` ve bir CDXJ endeksi.
- Yerli bir Ed25519 açar ile imzalav (WACZ-Auth) ve sazlanabilir bir TSA'dan RFC 3161 itimatlı vaqıt damğaları.
- `martor verify FILE.wacz`: açıq çıqış kodlarına malik, qurcalav sınav toplamı ile desteklengen oflayn tekşerici.
- Alt menba tutuvı (CSS, resimler, srcset) ve istegen olsa, DevTools protokolı üstünden brauzer tutuvı.

Bunlardan hiç biri daa tatbiq etilmegen: er bir madde `docs/issues/` içinde açıq bir vazifedir.

## Yığmaq ve sınamaq

```bash
cargo test --workspace
cargo run -p martor-cli -- sha256 Cargo.toml
```

## Qatqı qoşuñız

`CONTRIBUTING.md` dosyasını oquñız, `docs/issues/` içinden `good first issue` etiketli bir vazife saylañız ve bir pull request açıñız. Hiç bir qatqı küçük degildir: bir cedvel satırı, bir test yaki bir tercime de sayılır.

## Serbest tatbiq

Açıq şartnamelerden ve derslıklerden yazılğandır; üçünci taraf menba kodı kopiyalanmağan (bakıñız `CLEANROOM.md`).

## Lisenziya

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Destek

Trade-free: közetüv yoq, reklâma yoq. Faydalı bulsañız, müellifke destek olabilirsiñiz: https://buymeacoffee.com/echo.of.the.strings
