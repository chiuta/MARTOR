# MARTOR — οι πρώτες δέκα εργασίες

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · **Ελληνικά** · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Δημιουργήστε τες στο GitHub με `scripts/create-issues.sh OWNER/REPO`. Σχολιάστε σε ένα issue για να το διεκδικήσετε.

1. **Αξιολόγηση `warc` έναντι `warcat` έναντι δικού μας writer· καταγράψτε την απόφαση στο `docs/ADR-001.md`** — `help wanted`, `docs`, `area:warc`
   Συγκρίνετε άδειες (μόνο συμβατές με MIT), API, συντήρηση, υποστήριξη gzip ανά εγγραφή. Φτιάξτε πρωτότυπο μίας εγγραφής `response` με το καθένα.

2. **Εγγραφή εγγραφών WARC 1.1 request + response για ένα μόνο HTTPS GET** — `help wanted`, `area:warc`
   Συμπεριλάβετε `WARC-Date`, `WARC-Payload-Digest: sha256:…`, `WARC-Target-URI`. Δοκιμή με επανανάγνωση από ανεξάρτητο αναγνώστη.

3. **`WARC-Payload-Digest` και `WARC-Block-Digest` με το SHA-256 του δέντρου του κώδικα** — `good first issue`, `area:warc`
   Χρησιμοποιήστε το `martor_core::sha256`· προσθέστε streaming API (`update`/`finish`) ώστε τα μεγάλα σώματα να μην χρειάζεται να χωρούν στη μνήμη.

4. **Πακετάρισμα WACZ 1.1.1: `datapackage.json`, `pages.jsonl`, ευρετήριο CDXJ** — `help wanted`, `area:wacz`
   Zip χωρίς συμπίεση για το WARC. Πρέπει να ανοίγει στο ReplayWeb.page (τεκμηριώστε πώς το ελέγξατε).

5. **Υπογραφή WACZ-Auth με τοπικό κλειδί (πρώτα Ed25519)** — `help wanted`, `area:signing`
   Παραγάγετε το `datapackage-digest.json` σύμφωνα με το προσχέδιο· σημειώστε στον κώδικα τις αποκλίσεις από το προσχέδιο.

6. **Πελάτης χρονοσήμανσης RFC 3161 με ρυθμιζόμενο URL TSA** — `help wanted`, `area:tsa`
   Δημιουργήστε το αίτημα, αναλύστε το διακριτικό (token) της απάντησης, αποθηκεύστε το `.tsr` δίπλα στο αρχείο. Κανένα προεπιλεγμένο TSA στον κώδικα· τεκμηριώστε πώς επιλέγεται ένα.

7. **`martor verify FILE.wacz` — επαληθευτής εκτός σύνδεσης με σαφείς κωδικούς εξόδου** — `help wanted`, `area:cli`
   0 = περνούν όλοι οι έλεγχοι, 1 = παραποιημένο, 2 = μη υποστηριζόμενο/κακοσχηματισμένο. Εκτυπώνετε κάθε έλεγχο.

8. **Σουίτα δοκιμών παραποίησης: αλλαγή ενός byte σε κάθε αρχείο ενός αρχείου αρχειοθέτησης** — `good first issue`, `tests`
   Δημιουργήστε δείγμα αρχείου στη δοκιμή, αλλάξτε κάθε περιοχή byte μία φορά, επιβεβαιώστε ότι το `verify` αποτυγχάνει και λέει πού.

9. **Καταγραφή υποπόρων σελίδας (CSS, εικόνες, srcset) με τους κανόνες εξαγωγής συνδέσμων του VERIGA** — `help wanted`, `area:capture`
   Μελετήστε τον εξαγωγέα του VERIGA (MIT) και μεταφέρετε τους κανόνες· σεβαστείτε το robots.txt από προεπιλογή· ευγενή όρια ρυθμού.

10. **Προαιρετική καταγραφή μέσω προγράμματος περιήγησης με το πρωτόκολλο DevTools για σελίδες με πολλή JavaScript** — `help wanted`, `area:capture`
   Πίσω από cargo feature· πρώτα σημείωμα σχεδιασμού (ποιο πρόγραμμα περιήγησης, πώς καταγράφεται το επίπεδο δικτύου).
