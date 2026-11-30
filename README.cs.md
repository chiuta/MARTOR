# MARTOR — Forenzní zachycení webu: WARC/WACZ s haši, podpisy a důvěryhodnými časovými razítky, ověřitelné offline.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · **Čeština** · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Verze: 0.1.0-alpha.1 · Naposledy aktualizováno: 2026-11-22

🌐 https://martor.chiuta.ro

## Stav

Raná kostra (pre-alfa): pracovní prostor (workspace) se sestaví a testy v CI procházejí. Každá plánovaná funkce je otevřený úkol v `docs/issues/`.

## Plánovaný rozsah

- Záznamy požadavků a odpovědí WARC 1.1 pro zachycení HTTPS, s kontrolními součty obsahu a bloku (SHA-256).
- Balení WACZ 1.1.1: `datapackage.json`, `pages.jsonl` a index CDXJ.
- Podepisování lokálním klíčem Ed25519 (WACZ-Auth) a důvěryhodná časová razítka RFC 3161 z konfigurovatelné TSA.
- `martor verify FILE.wacz`: offline ověřovač s jasnými návratovými kódy, podložený sadou testů proti manipulaci.
- Zachycení podzdrojů (CSS, obrázky, srcset) a volitelně zachycení prohlížečem přes protokol DevTools.

Nic z toho zatím není implementováno: každá položka je otevřený úkol v `docs/issues/`.

## Sestavení a testy

```bash
cargo test --workspace
cargo run -p martor-cli -- sha256 Cargo.toml
```

## Přispívání

Přečtěte si `CONTRIBUTING.md`, vyberte si úkol označený `good first issue` z `docs/issues/` a otevřete pull request. Žádný příspěvek není příliš malý: počítá se řádek tabulky, test i překlad.

## Nezávislá implementace

Napsáno podle veřejných specifikací a učebnic; žádný zdrojový kód třetích stran se nekopíruje (viz `CLEANROOM.md`).

## Licence

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Podpora

Bez obchodování (trade-free): bez sledování, bez reklam. Pokud je to užitečné, můžete autora podpořit: https://buymeacoffee.com/echo.of.the.strings
