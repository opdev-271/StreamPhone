# StreamPhone: když něco nefunguje

[English](TROUBLESHOOTING.md) · **Čeština** · [Slovenčina](TROUBLESHOOTING.sk.md) · [Deutsch](TROUBLESHOOTING.de.md) · [Polski](TROUBLESHOOTING.pl.md) · [Español](TROUBLESHOOTING.es.md) · [Français](TROUBLESHOOTING.fr.md)

Najdi svůj problém níže a zkoušej kroky postupně; většinu problémů vyřeší první dva. Když nic nepomůže, vyplň hlášení na konci (nebo list v `StreamPhone-problem-report.xlsx`) a pošli ho.

## Nejdřív rychle zkontroluj

- [ ] StreamPhone na počítači běží (jeho ikona je v oznamovací oblasti nebo v liště).
- [ ] Telefon i počítač jsou připojené ke stejnému routeru a telefon není na Wi-Fi pro hosty.
- [ ] V aplikaci na počítači je na záložce **Připojení** zapnuté **Povolit Wi-Fi**.
- [ ] Máš nejnovější verzi na počítači i v telefonu ([vydání](https://github.com/opdev-271/StreamPhone/releases)).
- [ ] Zavření a nové spuštění StreamPhone na obou zařízeních nepomohlo.

## Časté problémy

### 1. Telefon nenajde počítač

1. Projdi rychlou kontrolu výše, hlavně Wi-Fi pro hosty: ta zařízení od sebe schválně odděluje.
2. Když záložka **Připojení** píše, že firewall Windows může telefon blokovat, klikni na **Povolit ve firewallu** a potvrď.
3. Když je počítač ve více sítích (kabel i Wi-Fi, VPN, virtuální počítače), vyber jinou adresu v poli **Síť počítače**; má začínat stejně jako adresa telefonu.
4. Android 17 a novější: aplikace musí smět vyhledávat zařízení v okolí (Nastavení → Aplikace → StreamPhone → Oprávnění).
5. Mac: povol StreamPhone vyhledávat zařízení v místních sítích (Nastavení systému → Soukromí a zabezpečení → Místní síť).
6. Pořád nic? V aplikaci v telefonu klepni na **Zadat adresu** a opiš adresu a kód ze záložky **Připojení**.

### 2. Windows StreamPhone nenainstaluje nebo nespustí

1. „Systém Windows ochránil váš počítač“: klikni na **Další informace** → **Přesto spustit**.
2. „Inteligentní řízení aplikací zablokovalo aplikaci“: StreamPhone zatím není digitálně podepsaný. Viz *Smart App Control* v README: počkat na podepsané vydání, zkusit starší verzi, nebo (opatrně) Smart App Control vypnout.
3. Zastavit ho může i antivirus; povol tam StreamPhone.

### 3. Párovací kód nefunguje

1. Kód platí jednou a 10 minut. Klikni na záložce **Připojení** na **Nový kód** a použij ten nový.
2. Po osmi špatných pokusech se kód vymění; použij nový, který ukazuje počítač.
3. Opiš ho přesně; na velikosti písmen nezáleží.

### 4. Na počítači se neobjeví otázka, když se telefon chce připojit

1. Může být za jinými okny; podívej se na hlavní panel nebo do Docku.
2. Najednou se ukazuje jen jedna otázka. Po **Ne** musí stejný telefon minutu počkat, než se zeptá znovu.
3. Na Macu se otázka po 90 vteřinách sama zavře jako ne.

### 5. Telefon se připojí, ale tlačítka nic nedělají

1. Tlačítko, které spouští program, potřebuje správnou cestu pro tvůj počítač; uprav ji na záložce **Tlačítka**.
2. Klávesové zkratky jdou do okna, které je vepředu; nejdřív klikni do programu.
3. Některé programy spuštěné jako správce ignorují klávesy od běžného programu.
4. Mac: povol StreamPhone v Nastavení systému → Soukromí a zabezpečení → **Zpřístupnění** a **Automatizaci** pro Spotify a Hudbu.

### 6. Nefunguje připojení kabelem

1. Zapni v telefonu **Ladění USB** (Možnosti pro vývojáře) a po připojení potvrď „Povolit ladění USB“.
2. Počítač potřebuje `adb` (Android platform-tools); dej `adb.exe` s jeho dvěma knihovnami do složky, kam se StreamPhone nainstaloval.
3. Zkus jiný kabel nebo port: některé kabely jen nabíjejí.
4. Wi-Fi nic z toho nepotřebuje a je doporučená cesta.

### 7. Widget přehrávače nic neukazuje

1. Windows: přehrávač musí hlásit, co hraje, ovládání médií ve Windows (Spotify, prohlížeče a většina přehrávačů to dělá).
2. Mac: podporované jsou jen Spotify a Hudba.
3. Nejdřív něco pusť; widget ukazuje jen to, co hraje nebo je pozastavené.

### 8. Obrazovka telefonu zhasíná

1. Aplikace pro Android drží obrazovku rozsvícenou sama.
2. V prohlížeči se po načtení jednou dotkni stránky; když přesto zhasíná, zapni *Možnosti pro vývojáře → Nevypínat obrazovku* (Android) nebo nastav *Uzamčení → Nikdy* (iPhone).

### 9. Discord nikoho neukazuje nebo ne mé přátele

1. Discord aplikacím nedává tvůj seznam přátel; StreamPhone vidí jen lidi na serverech, kde je tvůj vlastní bot, nebo na serverech se zapnutým widgetem.
2. Stav bota „Chybí intenty“: zapni v Developer Portalu *Presence Intent* a *Server Members Intent*.
3. Stav bota „Discord odmítl token“: vlož nový token (Reset Token).
4. Jména přátel piš tak, jak je ukazuje Discord.

### 10. Aplikace v telefonu se sama zavírá

1. Spusť ji znovu: řádek dole napíše, proč se zavřela. Klepnutím zkopíruješ podrobnosti; vlož je do hlášení.

### 11. Aktualizace se nepovede

1. Stáhni instalátor ze stránky vydání a spusť ho sám.
2. Když Windows novou verzi zablokuje (Smart App Control), používej dál tu, kterou máš.

### 12. Špatný jazyk

1. V aplikaci na počítači vyber jazyk nahoře vedle názvu. **Podle zařízení** použije jazyk každého zařízení.

## Hlášení

Zkopíruj, vyplň a pošli. Hodně pomůžou snímky obrazovky.

```
Verze StreamPhone na počítači: (záložka Připojení → Aktualizace → Nainstalovaná verze)
Verze StreamPhone v telefonu: (Android: Nastavení → Aplikace → StreamPhone)
Počítač: (Windows 10/11 nebo macOS a jeho verze)
Telefon: (model a verze Androidu, nebo iPhone)
Připojení: (Wi-Fi / kabel / prohlížeč)
Problém ze seznamu výše: 
Co jsi udělal(a): (krok za krokem)
Co se stalo: (přesné chybové hlášky)
Co jsi čekal(a): 
Podrobnosti o pádu z telefonu: (když se aplikace sama zavřela)
```

## Kam to poslat

Formulářem dole na stránce StreamPhone: https://opdev.pages.dev/p/streamphone. Vlož hlášení do zprávy (nebo přilož vyplněný list) a přidej snímky obrazovky; snímek jde vložit i rovnou do zprávy.

Nebo založ nový požadavek (issue) na GitHubu: https://github.com/opdev-271/StreamPhone/issues (přilož snímky obrazovky a vyplněný list).
