# Konzept: der gemeinsame Speicherdienst

[English](architecture.md)

## Ziel

Ein Speicher für die ganze Flotte: Die Knoten geben ihren freien Platz in einen
gemeinsamen, replizierten Pool. Weitere Speicher (NAS, Cloud, vorhandener
Shared Storage) werden angeschlossen und hier verwaltet. Nach außen gibt es einheitliche
**Speicherklassen**. Der Dienst ist hochverfügbar und so schnell wie die Physik erlaubt.

## Was „ultraschnell“ heißen kann

Ein Schreiben ist erst sicher, wenn genügend Kopien angekommen sind. Liegen diese an
anderen Orten, dauert jedes Schreiben mindestens so lange wie die Leitung dorthin. Kein
Programm ändert das. Deshalb:

- **Lesen** kommt von der nächsten Kopie.
- Klassen für schnelles Schreiben halten ihre synchronen Kopien **innerhalb eines LAN**;
  an andere Orte geht es zeitversetzt.
- Leistungsziele werden erst nach Messungen auf echter Hardware genannt.

## Bausteine – bewusst keine eigene Speicher-Engine

Eine eigene verteilte Engine bräuchte Jahre, bis man ihr Daten anvertrauen kann. Der
Dienst setzt bewährte Software zusammen und baut nur, was fehlt.

| Schicht | Baustein | Warum | Stand |
| --- | --- | --- | --- |
| Planung | **eigener Planer (Rust)** | Wer gibt wie viel, wer nutzt nur, was übersteht welchen Ausfall | **gebaut, getestet** |
| Pool (Objekte) | [Garage](https://garagehq.deuxfleurs.fr/) (Rust, AGPL-3.0) | Für kleine Knoten an verschiedenen Orten gebaut; Kapazität je Knoten und Zonen; Knoten ohne Kapazität als Gateway; [Layout](https://garagehq.deuxfleurs.fr/documentation/operations/layout/) | geplant |
| Entfernte Speicher | [rclone](https://rclone.org/) mit `crypt` | NAS (SMB, SFTP), S3-Clouds, [Internxt](https://rclone.org/internxt/); vor dem Hochladen verschlüsselt | geplant |
| Gemeinsames Dateisystem (POSIX, NFS) | offen: JuiceFS auf dem Pool oder SeaweedFS | braucht eine hochverfügbare Metadatenbank; muss erst gemessen werden | **offen** |
| Gemeinsamer Blockspeicher | LINSTOR/DRBD, nur innerhalb eines Ortes | synchrones Schreiben ist [nie schneller als die Netzlaufzeit](https://linbit.com/drbd-user-guide/linstor-guide/); braucht ein Kernelmodul und praktisch drei Knoten | später |

## Wer wie viel gibt

- Jeder Knoten gibt: freier Platz − Bedarf seiner Anwendungen − Reserve (Anteil und
  Mindestwert).
- Je Knoten kannst du selbst festlegen, wie viele GB er gibt (auch 0).
- Liegt das Angebot unter der **Schwelle**, speichert der Knoten nichts und ist nur
  **Gateway**: Er nutzt den Speicher wie alle anderen. Das trifft typischerweise NUCs.
- Jede Kopie liegt auf einem anderen Knoten, und die Kopien eines Datenstücks liegen an
  mindestens **N Orten** (`min_places`). Mit 2 übersteht der Pool den Verlust eines
  ganzen Ortes. Mit 3 übersteht er mehr, aber der kleinste Ort begrenzt dann alles. Der
  Planer zeigt beides.
- **Drei Kopien** sind der Normalfall: Schreiben geht weiter, wenn ein Knoten fehlt. Mit
  zwei Kopien steht das Schreiben, solange ein Knoten weg ist.

## Speicherklassen nach außen

| Klasse | Zugang | Wofür |
| --- | --- | --- |
| Backup im Pool | S3 | schnelle Wiederherstellung im eigenen Netz |
| Backup außer Haus | zweite Kopie auf einen angeschlossenen Speicher, verschlüsselt | Brand, Diebstahl – heute die größte Lücke von OpsTend |
| Dateien | S3, WebDAV | Anwendungen und Menschen |
| Gemeinsames Dateisystem | NFS/POSIX | mehrere Anwendungen auf denselben Daten (offen) |
| Block | DRBD-Gerät | VM- und Datenbank-Platten innerhalb eines Ortes (später) |

## Anschlüsse für entfernte Speicher

Jeder Anschluss sagt, was er kann (Lesen, Schreiben, Prüfsummen, Löschen) und wie viel
Platz er hat. **Internxt:** rclone unterstützt Internxt (Stufe 2, extern gepflegt, ohne
Prüfsummen). Laut [Internxt](https://help.internxt.com/en/articles/13430180-how-to-set-up-native-rclone-support-for-internxt-drive)
setzt der native Zugang den höchsten Tarif voraus, und die Anmeldung braucht einen
Browser; auf Servern ist das umständlich. Alternative: Internxts WebDAV. Beides muss mit
einem echten Konto geprüft werden, bevor es als unterstützt gilt. Weil Prüfsummen
fehlen, prüft der Dienst Kopien selbst.

## Sicherheit

- Verbindungen zwischen den Knoten laufen verschlüsselt, über Standorte durch das VPN.
- Entfernte Speicher bekommen nur verschlüsselte Daten; der Schlüssel bleibt bei dir und
  liegt auch im Wiederherstellungs-Paket, nicht nur im Speicher selbst.
- Zugangsdaten kommen aus dem Geheimnisspeicher von OpsTend.
- NFS hat keine echte Anmeldung ([rclone-NFS](https://rclone.org/commands/rclone_serve_nfs/)
  ist zudem experimentell) – NFS nur in abgeschottete Anwendungsnetze, nie ins LAN.
- **Keine Henne-Ei-Falle:** OpsTend behält seine eigenen Daten selbst; der Dienst lässt
  sich ohne den Speicher wiederherstellen.

## Wie OpsTend ihn nutzt

OpsTend betreibt den Dienst als Systemdienst (Steckplatz `storage`), liefert dem Planer
die Fakten der Knoten (freier Platz, Bedarf, Ort), zeigt den Plan **vor** jeder Änderung
als Vorschau und führt ihn als Auftrag aus. Backups von Anwendungen gehen in den Pool und
eine zweite Kopie außer Haus.

## Reihenfolge

1. ✅ Planer mit Tests.
2. Pool ausrollen: Garage als Container auf Linux-Knoten, Layout aus dem Plan,
   Gesundheitsprüfung; **auf echten Maschinen** inklusive Knotenausfall.
3. Backups in den Pool und erste Kopie außer Haus (NAS und S3), danach Internxt mit
   echtem Konto. Das schließt die größte Lücke zuerst.
4. Gemeinsames Dateisystem: beide Kandidaten messen, dann entscheiden.
5. Blockspeicher innerhalb eines Ortes.

## Noch zu entscheiden

- **Gemeinsames Dateisystem:** JuiceFS oder SeaweedFS (nach Messung).
- **Lizenz:** Garage ist AGPL-3.0. Unverändert als eigener Dienst betrieben ist das
  unkritisch; Änderungen an Garage müssten veröffentlicht werden.
