# Konzept: der gemeinsame Speicherdienst

[English](architecture.md)

Dieses Dokument beschreibt einen Entwurf. Davon ist nur der Kapazitätsplaner gebaut und
getestet. Alles andere hier Beschriebene gibt es in diesem Repository nicht, und
ausgerollt wird damit nichts.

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
- Leistungswerte nennt dieses Dokument nicht: Auf echter Hardware ist nichts gemessen.

## Bausteine – bewusst keine eigene Speicher-Engine

Eine eigene verteilte Engine bräuchte Jahre, bis man ihr Daten anvertrauen kann. Der
Dienst setzt bewährte Software zusammen und baut nur, was fehlt.

| Schicht | Baustein | Warum | Stand |
| --- | --- | --- | --- |
| Planung | **eigener Planer (Rust)** | Wer gibt wie viel, wer nutzt nur, was übersteht welchen Ausfall | **gebaut, getestet** |
| Pool (Objekte) | [Garage](https://garagehq.deuxfleurs.fr/) (Rust, AGPL-3.0) | Für kleine Knoten an verschiedenen Orten gebaut; Kapazität je Knoten und Zonen; Knoten ohne Kapazität als Gateway; [Layout](https://garagehq.deuxfleurs.fr/documentation/operations/layout/) | nicht gebaut |
| Entfernte Speicher | [rclone](https://rclone.org/) mit `crypt` | ein Weg zu Speichern außerhalb des Pools, gleich welche Technik sie sprechen (siehe *Anschlüsse*); vor dem Hochladen verschlüsselt | nicht gebaut |
| Gemeinsames Dateisystem (POSIX, NFS) | nicht entschieden: JuiceFS auf dem Pool oder SeaweedFS | braucht eine hochverfügbare Metadatenbank; keines von beiden ist gemessen | nicht gebaut |
| Gemeinsamer Blockspeicher | LINSTOR/DRBD, nur innerhalb eines Ortes | synchrones Schreiben ist [nie schneller als die Netzlaufzeit](https://linbit.com/drbd-user-guide/linstor-guide/); braucht ein Kernelmodul und praktisch drei Knoten | nicht gebaut |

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

Der Entwurf kennt fünf Klassen; keine davon ist gebaut.

| Klasse | Zugang | Wofür |
| --- | --- | --- |
| Backup im Pool | S3 | schnelle Wiederherstellung im eigenen Netz |
| Backup außer Haus | zweite Kopie auf einen angeschlossenen Speicher, verschlüsselt | Brand, Diebstahl |
| Dateien | S3, WebDAV | Anwendungen und Menschen |
| Gemeinsames Dateisystem | NFS/POSIX | mehrere Anwendungen auf denselben Daten |
| Block | DRBD-Gerät | VM- und Datenbank-Platten innerhalb eines Ortes |

## Anschlüsse für entfernte Speicher

Ein Anschluss bindet Speicher an, der nicht zum Pool gehört. Anschlüsse richten sich nach
der Technik, die ein Speicher spricht, nicht nach der Firma dahinter:

| Art des Speichers | Erreicht über |
| --- | --- |
| Platten in den eigenen Rechnern der Flotte | den Pool selbst: jeder Knoten gibt seinen Anteil (siehe *Wer wie viel gibt*) |
| Ein NAS im lokalen Netz, auch Geräte mit Hersteller-Cloud (etwa WD My Cloud) | SMB, NFS, SFTP oder WebDAV, je nachdem, was das Gerät lokal anbietet |
| Objektspeicher | die S3-Schnittstelle |
| Cloud-Laufwerke für Menschen (etwa Google Drive, Dropbox oder iCloud Drive, auch verschlüsselte) | die eigene Schnittstelle des Anbieters über das passende rclone-Backend, oder WebDAV, wo der Anbieter es bietet |

Jeder Anschluss sagt, was er kann (Lesen, Schreiben, Prüfsummen, Löschen), wie die
Anmeldung läuft (ein Schlüssel oder ein Mensch im Browser) und wie viel Platz er hat.
Cloud-Laufwerke für Menschen unterscheiden sich hier am stärksten: Die Anmeldung braucht
oft einen Browser, was auf Servern umständlich ist; manche liefern keine Prüfsummen;
manche begrenzen die Anfragen. Wo Prüfsummen fehlen, prüft der Dienst im Entwurf Kopien
selbst. Kein Anschluss ist mit einem echten Gerät oder Konto geprüft, also gilt keiner
als unterstützt.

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

Im Entwurf betreibt OpsTend den Dienst als Systemdienst (Steckplatz `storage`), liefert
dem Planer die Fakten der Knoten (freier Platz, Bedarf, Ort), zeigt den Plan **vor** jeder
Änderung als Vorschau und führt ihn als Auftrag aus; Backups von Anwendungen gehen in den
Pool und eine zweite Kopie außer Haus. Nichts davon ist gebaut: OpsTend meldet den
Steckplatz `storage` als etwas, das es nicht bereitstellen kann. Die eigenen Backups von
OpsTend, auch die
[Kopien außerhalb der Flotte mit restic](https://grethel-labs.github.io/opstend/backups.html),
nutzen diesen Dienst nicht.

## Nicht entschieden

- **Gemeinsames Dateisystem:** JuiceFS oder SeaweedFS; keines von beiden ist gemessen.
- **Lizenz:** Garage ist AGPL-3.0. Unverändert als eigener Dienst betrieben ist das
  unkritisch; Änderungen an Garage müssten veröffentlicht werden.
