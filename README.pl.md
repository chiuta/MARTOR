# MARTOR — Śledcze (forensic) przechwytywanie stron WWW: WARC/WACZ z haszami, podpisami i zaufanymi znacznikami czasu, weryfikowalne offline.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · **Polski** · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Wersja: 0.1.0-alpha.1 · Ostatnia aktualizacja: 2026-11-22

🌐 https://martor.chiuta.ro

## Stan

Wczesny szkielet (pre-alfa): przestrzeń robocza (workspace) się buduje, a testy przechodzą w CI. Każda planowana funkcja jest otwartym zadaniem w `docs/issues/`.

## Planowany zakres

- Rekordy żądań i odpowiedzi WARC 1.1 dla przechwytywania HTTPS, z skrótami treści i bloku (SHA-256).
- Pakowanie WACZ 1.1.1: `datapackage.json`, `pages.jsonl` i indeks CDXJ.
- Podpisywanie lokalnym kluczem Ed25519 (WACZ-Auth) i zaufane znaczniki czasu RFC 3161 z konfigurowalnego TSA.
- `martor verify FILE.wacz`: weryfikator offline z czytelnymi kodami wyjścia, poparty zestawem testów odporności na manipulację.
- Przechwytywanie zasobów podrzędnych (CSS, obrazy, srcset) oraz opcjonalnie przechwytywanie przez przeglądarkę za pomocą protokołu DevTools.

Nic z tego nie jest jeszcze zaimplementowane: każda pozycja jest otwartym zadaniem w `docs/issues/`.

## Budowanie i testy

```bash
cargo test --workspace
cargo run -p martor-cli -- sha256 Cargo.toml
```

## Współpraca

Przeczytaj `CONTRIBUTING.md`, wybierz zadanie z etykietą `good first issue` z `docs/issues/` i otwórz pull request. Żaden wkład nie jest za mały: liczy się wiersz tabeli, test czy tłumaczenie.

## Niezależna implementacja

Napisane na podstawie publicznych specyfikacji i podręczników; nie kopiuje się żadnego kodu źródłowego osób trzecich (zob. `CLEANROOM.md`).

## Licencja

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Wsparcie

Bez handlu (trade-free): bez śledzenia, bez reklam. Jeśli jest to przydatne, możesz wesprzeć autora: https://buymeacoffee.com/echo.of.the.strings
