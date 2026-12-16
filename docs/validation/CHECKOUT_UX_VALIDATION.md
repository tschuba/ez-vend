---
title: Checkout-Bedienung
parent: Validation
---

# Checkout-Bedienung – manuelle Validierung

Gilt für die Kassenansicht (`/checkout`): Summen-Kacheln, Löschen-Bestätigung,
Abschließen-Button, Toast/Footer und Touch-Größen. Automatisiert abgedeckt ist
nur die Logik (`cargo test -p ez-vend-ui --lib`); Layout, Timing, Touch, Safari
und Screenreader sind **nur manuell** prüfbar. Es gibt keine Layout-Tests.

Start: `trunk serve` in `crates/app`. Zwei Veranstaltungen anlegen:
Fremdverkauf (ein Verkäufer, ein Kauf) und Direktverkauf (Produkt „Cola“,
ein Kauf). Im Fremdverkauf einen Artikel im Warenkorb lassen (Entwurf).

Geräte: Laptop (1024 und 1440 px), Tablet quer (1180 × 820) und Safari.
Telefon-Breiten sind noch nicht im Fokus (siehe unten).

## Laufende Summen (Kacheln)

- [ ] Schmaler Container: „Gesamtumsatz“ steht allein in einer Zeile, „Artikel“ und „Kassiervorgänge“ darunter.
- [ ] Breiter Container (1024/1440 px): alle drei Kacheln in einer Zeile, gleich hoch, kein Überlauf.
- [ ] Betrag mit sechs Stellen (z. B. 999.999,99 €) bricht nicht um und läuft nicht aus der Kachel.
- [ ] Englisch: Beschriftungen lauten „Sales“, „Items“, „Checkouts“ und passen in die Kachel.
- [ ] **Safari:** Layout wie oben (Container Queries brauchen Safari 16+).

## Löschen eines Artikels (Inline-Bestätigung)

- [ ] Tippen auf einen Artikel im Warenkorb zeigt „Unwiderruflich löschen?“.
- [ ] Nach ca. 5 s ohne Eingabe verschwindet die Bestätigung von selbst; der Artikel bleibt erhalten.
- [ ] Tippen auf eine andere Stelle oder Escape schließt sie sofort.
- [ ] Anderen Artikel antippen, während einer bestätigt wird: die 5 s beginnen neu.
- [ ] Mengen-Modal (Direktverkauf) offen: die Bestätigung schließt sich dahinter nicht und das Modal bleibt bedienbar.
- [ ] Zweites Tippen innerhalb von 5 s löscht den Artikel.
- [ ] Verkäuferliste: Löschen-Bestätigung verhält sich unverändert (kein Timeout).
- [ ] Die Bestätigung für den ganzen Warenkorb (Papierkorb-Button) ist ein Modal und hat keinen Timeout.

## Abschließen-Button

- [ ] Optisch unverändert: grüner Button mit Geldbörsen-Symbol und Betrag, ohne Textbeschriftung.
- [ ] Screenreader (VoiceOver/TalkBack): Der Button wird als „Abschließen € 7,50“ vorgelesen (nicht nur als Betrag).
- [ ] Sprache auf Englisch: Der Name lautet „Finish sale“ plus Betrag.

## Toast und Footer

- [ ] Ein Toast (z. B. „Verkäufer-ID ist erforderlich“) verdeckt den Footer (Backup-Hinweis, Version) nicht.
- [ ] Footer mit PWA-Banner oder Backup-Hinweis: Der Toast sitzt weiterhin oberhalb des Footers.
- [ ] Letzter Eintrag in „Letzte Kassiervorgänge“ lässt sich bis ganz unten scrollen und ist nicht vom Footer verdeckt.
- [ ] Hinweis: Ein Toast darf kurz Seiteninhalt überlagern; das ist beabsichtigt.

## Touch-Größen (mind. 44 × 44 px)

- [ ] Fremdverkauf: Tastatur-, Fehlerton- und Regeln-Button sowie der Papierkorb-Button sind mindestens 44 px hoch.
- [ ] Direktverkauf, Produktmodus: „Preis“, Gruppentitel-Auge und Fehlerton mindestens 44 px hoch.
- [ ] Direktverkauf, Preismodus: „Produkte“, Tastatur und Fehlerton mindestens 44 px hoch.
- [ ] Toolbar umbricht auf schmalen Tablets nicht unschön und überlappt nichts.
- [ ] Kein ungewolltes Doppel-Tippen/Zoom auf iPad (Touch-Manipulation).
- [ ] Der Löschen-Streifen eines Artikels ist ganzflächig antippbar (über 44 px hoch).

## Hinweistexte Direktverkauf

- [ ] Direktverkauf ohne Produkte: Checkout und Bearbeiten-Seite zeigen denselben Text („… Direktverkauf benötigt Produkte.“, englisch „… Direct Sale requires products.“).

## Entwicklung

- [ ] `trunk serve` baut nach Änderung einer Datei in `crates/ui/locales/` selbst neu (Inhaltsänderung, nicht nur `touch`).

## Telefon (360 × 640 hochkant, 640 × 360 quer)

- [ ] Checkout: Tastenfeld mit Aktionsreihe ist per Scrollen vollständig erreichbar, Tasten mindestens 48 px hoch.
- [ ] Querformat (Höhe ≤ 480 px): Footer klebt nicht am unteren Rand, sondern steht am Seitenende und verdeckt keine Eingaben.
- [ ] Bericht: Summen-Kacheln stehen zweispaltig statt einspaltig gestapelt.
- [ ] Bericht, Fremdverkauf: Verkäufertabelle scrollt bei sehr langen IDs seitlich, die Seite selbst bleibt innerhalb der Breite.
- [ ] Bericht: Seitenumschaltung unter der Tabelle erscheint nur bei mehr als einer Seite; die Umschaltung bricht auf schmalen Geräten sauber um.
- [ ] Direktverkauf, Checkout und Produkte-Tab: Produktkacheln stehen unter 420 px Breite zweispaltig, lange Namen (z. B. „Apfelschorle“, „Käsekuchen mit Sahne“) werden vollständig angezeigt.
- [ ] Bearbeiten-Seite: Direktverkauf/Fremdverkauf-Schalter mindestens 44 px hoch.
- [ ] Safari iOS: dieselben Punkte (Container-Queries ab Safari 16).

## Bewusst noch offen (Telefon)

Nicht geprüft: Einstellungen und Bearbeiten-Seite jenseits der Schalter
(Eingabefelder sind 42 px hoch, Links im Footer klein).
