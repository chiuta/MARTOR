# MARTOR — Εγκληματολογική αρχειοθέτηση ιστού: WARC/WACZ με κατακερματισμούς (hash), υπογραφές και αξιόπιστες χρονοσφραγίδες, επαληθεύσιμο εκτός σύνδεσης.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · **Ελληνικά** · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Έκδοση: 0.1.0-alpha.1 · Τελευταία ενημέρωση: 2026-11-22

🌐 https://martor.chiuta.ro

## Κατάσταση

Πρώιμος σκελετός (προ-άλφα): ο χώρος εργασίας (workspace) μεταγλωττίζεται και οι έλεγχοι περνούν στο CI. Κάθε προγραμματισμένο χαρακτηριστικό είναι ανοιχτή εργασία στο `docs/issues/`.

## Προγραμματισμένο εύρος

- Εγγραφές αιτήματος/απόκρισης WARC 1.1 για μια λήψη HTTPS, με συνόψεις (digests) του περιεχομένου και του μπλοκ (SHA-256).
- Πακετάρισμα WACZ 1.1.1: `datapackage.json`, `pages.jsonl` και ένα ευρετήριο CDXJ.
- Υπογραφή με τοπικό κλειδί Ed25519 (WACZ-Auth) και αξιόπιστες χρονοσφραγίδες RFC 3161 από ρυθμιζόμενο TSA.
- `martor verify FILE.wacz`: επαληθευτής εκτός σύνδεσης με σαφείς κωδικούς εξόδου, που υποστηρίζεται από σύνολο δοκιμών παραποίησης.
- Λήψη υπο-πόρων (CSS, εικόνες, srcset) και, προαιρετικά, λήψη μέσω προγράμματος περιήγησης με το πρωτόκολλο DevTools.

Τίποτα από αυτά δεν έχει υλοποιηθεί ακόμη: κάθε στοιχείο είναι ανοιχτή εργασία στο `docs/issues/`.

## Μεταγλώττιση και έλεγχοι

```bash
cargo test --workspace
cargo run -p martor-cli -- sha256 Cargo.toml
```

## Συνεισφορά

Διαβάστε το `CONTRIBUTING.md`, επιλέξτε μια εργασία με την ετικέτα `good first issue` από το `docs/issues/` και ανοίξτε ένα pull request. Καμία συνεισφορά δεν είναι πολύ μικρή: μετράει μια γραμμή πίνακα, ένας έλεγχος ή μια μετάφραση.

## Ανεξάρτητη υλοποίηση

Γράφτηκε από δημόσιες προδιαγραφές και εγχειρίδια· δεν αντιγράφεται κώδικας τρίτων (βλ. `CLEANROOM.md`).

## Άδεια χρήσης

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Υποστήριξη

Χωρίς εμπορευματοποίηση (trade-free): χωρίς παρακολούθηση, χωρίς διαφημίσεις. Αν σας φανεί χρήσιμο, μπορείτε να στηρίξετε τον δημιουργό: https://buymeacoffee.com/echo.of.the.strings
