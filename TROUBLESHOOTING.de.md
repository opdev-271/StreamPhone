# StreamPhone: wenn etwas nicht funktioniert

[English](TROUBLESHOOTING.md) · [Čeština](TROUBLESHOOTING.cs.md) · [Slovenčina](TROUBLESHOOTING.sk.md) · **Deutsch** · [Polski](TROUBLESHOOTING.pl.md) · [Español](TROUBLESHOOTING.es.md) · [Français](TROUBLESHOOTING.fr.md)

Such dein Problem unten und probiere die Schritte der Reihe nach; die ersten beiden lösen die meisten Probleme. Wenn nichts hilft, füll den Bericht am Ende aus (oder das Blatt in `StreamPhone-problem-report.xlsx`) und schick ihn.

## Zuerst kurz prüfen

- [ ] StreamPhone läuft auf dem Computer (sein Symbol ist im Infobereich oder in der Menüleiste).
- [ ] Telefon und Computer hängen am selben Router, und das Telefon ist nicht im Gäste-WLAN.
- [ ] In der Computer-App ist im Tab **Verbindung** die Option **WLAN erlauben** eingeschaltet.
- [ ] Du hast die neueste Version auf dem Computer und dem Telefon ([Releases](https://github.com/opdev-271/StreamPhone/releases)).
- [ ] StreamPhone auf beiden Geräten zu schließen und neu zu starten hat nicht geholfen.

## Häufige Probleme

### 1. Das Telefon findet den Computer nicht

1. Geh die Kurzprüfung oben durch, vor allem das Gäste-WLAN: Gästenetze trennen Geräte absichtlich.
2. Wenn der Tab **Verbindung** meldet, dass die Windows-Firewall das Telefon blockieren könnte, klick auf **In der Firewall zulassen** und bestätige.
3. Ist der Computer in mehreren Netzwerken (Kabel und WLAN, VPN, virtuelle Maschinen), wähl unter **Netzwerk des Computers** eine andere Adresse; sie sollte gleich beginnen wie die Adresse des Telefons.
4. Android 17 und neuer: Die App muss Geräte in der Nähe finden dürfen (Einstellungen → Apps → StreamPhone → Berechtigungen).
5. Mac: Erlaube StreamPhone, Geräte im lokalen Netzwerk zu finden (Systemeinstellungen → Datenschutz & Sicherheit → Lokales Netzwerk).
6. Immer noch nichts? Tippe in der Telefon-App auf **Adresse eingeben** und gib Adresse und Code aus dem Tab **Verbindung** ein.

### 2. Windows installiert oder startet StreamPhone nicht

1. „Der Computer wurde durch Windows geschützt“: klick auf **Weitere Informationen** → **Trotzdem ausführen**.
2. „Intelligente App-Steuerung hat eine App blockiert“: StreamPhone ist noch nicht signiert. Siehe *Smart App Control* in der README: auf eine signierte Version warten, eine ältere Version versuchen oder (vorsichtig) Smart App Control ausschalten.
3. Auch ein Virenscanner kann es stoppen; erlaube StreamPhone dort.

### 3. Der Kopplungscode funktioniert nicht

1. Ein Code gilt einmal und 10 Minuten. Klick im Tab **Verbindung** auf **Neuer Code** und nimm den neuen.
2. Nach acht falschen Versuchen wird der Code ersetzt; nimm den neuen, den der Computer zeigt.
3. Gib ihn genau so ein; Groß- und Kleinschreibung spielt keine Rolle.

### 4. Auf dem Computer erscheint keine Frage, wenn sich das Telefon verbinden will

1. Sie kann hinter anderen Fenstern liegen; schau in die Taskleiste oder ins Dock.
2. Es wird immer nur eine Frage gezeigt. Nach **Nein** muss dasselbe Telefon eine Minute warten, bevor es wieder fragt.
3. Auf dem Mac schließt sich die Frage nach 90 Sekunden von selbst als Nein.

### 5. Das Telefon verbindet sich, aber die Tasten tun nichts

1. Eine Taste, die ein Programm startet, braucht den richtigen Pfad auf deinem Computer; ändere ihn im Tab **Tasten**.
2. Tastenkombinationen gehen an das Fenster im Vordergrund; klick zuerst in das Programm.
3. Manche Programme, die als Administrator laufen, ignorieren Tasten von einem normalen Programm.
4. Mac: Erlaube StreamPhone unter Systemeinstellungen → Datenschutz & Sicherheit → **Bedienungshilfen** sowie **Automation** für Spotify und Musik.

### 6. Die Verbindung per Kabel funktioniert nicht

1. Schalte am Telefon **USB-Debugging** ein (Entwickleroptionen) und bestätige nach dem Anschließen „USB-Debugging zulassen“.
2. Der Computer braucht `adb` (Android platform-tools); leg `adb.exe` und seine zwei Bibliotheken in den Ordner, in den StreamPhone installiert wurde.
3. Probier ein anderes Kabel oder einen anderen Anschluss: manche Kabel laden nur.
4. WLAN braucht nichts davon und ist der empfohlene Weg.

### 7. Das Player-Widget zeigt nichts

1. Windows: Der Player muss sich bei der Mediensteuerung von Windows melden (Spotify, Browser und die meisten Player tun das).
2. Mac: Nur Spotify und Musik werden unterstützt.
3. Spiel zuerst etwas ab; das Widget zeigt nur, was läuft oder pausiert ist.

### 8. Der Bildschirm des Telefons geht aus

1. Die Android-App hält den Bildschirm von selbst an.
2. Im Browser tippe nach dem Laden einmal auf die Seite; geht er trotzdem aus, schalte *Entwickleroptionen → Aktiv lassen* ein (Android) oder stell *Automatische Sperre → Nie* ein (iPhone).

### 9. Discord zeigt niemanden oder nicht meine Freunde

1. Discord gibt Apps deine Freundesliste nicht; StreamPhone sieht nur Leute auf Servern, auf denen dein eigener Bot ist, oder auf Servern mit eingeschaltetem Widget.
2. Bot-Status „Intents fehlen“: Schalte im Developer Portal *Presence Intent* und *Server Members Intent* ein.
3. Bot-Status „Discord hat den Token abgelehnt“: Füge einen neuen Token ein (Reset Token).
4. Schreib die Namen der Freunde so, wie Discord sie zeigt.

### 10. Die App auf dem Telefon schließt sich von selbst

1. Starte sie wieder: Eine Zeile unten sagt, warum sie sich geschlossen hat. Tippe darauf, um die Details zu kopieren, und füg sie in den Bericht ein.

### 11. Das Update schlägt fehl

1. Lade den Installer von der Release-Seite und starte ihn selbst.
2. Blockiert Windows die neue Version (Smart App Control), nutze vorerst die, die du hast.

### 12. Falsche Sprache

1. Wähl in der Computer-App die Sprache oben neben dem Namen. **Wie das Gerät** nimmt die Sprache jedes Geräts.

## Bericht

Kopieren, ausfüllen und schicken. Screenshots helfen sehr.

```
StreamPhone-Version auf dem Computer: (Tab Verbindung → Updates → Installierte Version)
StreamPhone-Version auf dem Telefon: (Android: Einstellungen → Apps → StreamPhone)
Computer: (Windows 10/11 oder macOS und Version)
Telefon: (Modell und Android-Version, oder iPhone)
Verbindung: (WLAN / Kabel / Browser)
Problem aus der Liste oben: 
Was du gemacht hast: (Schritt für Schritt)
Was passiert ist: (genaue Fehlermeldungen)
Was du erwartet hast: 
Absturzdetails vom Telefon: (wenn sich die App von selbst geschlossen hat)
```

## Wohin damit

Über das Formular unten auf der StreamPhone-Seite: https://opdev.pages.dev/p/streamphone. Füg den Bericht in die Nachricht ein (oder häng das ausgefüllte Blatt an) und füg die Screenshots hinzu; ein Screenshot lässt sich auch direkt in die Nachricht einfügen.

Oder eröffne ein neues Issue auf GitHub: https://github.com/opdev-271/StreamPhone/issues (häng die Screenshots und das ausgefüllte Blatt an).
