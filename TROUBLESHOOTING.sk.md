# StreamPhone: keď niečo nefunguje

[English](TROUBLESHOOTING.md) · [Čeština](TROUBLESHOOTING.cs.md) · **Slovenčina** · [Deutsch](TROUBLESHOOTING.de.md) · [Polski](TROUBLESHOOTING.pl.md) · [Español](TROUBLESHOOTING.es.md) · [Français](TROUBLESHOOTING.fr.md)

Nájdi svoj problém nižšie a skúšaj kroky postupne; väčšinu problémov vyriešia prvé dva. Keď nič nepomôže, vyplň hlásenie na konci (alebo hárok v `StreamPhone-problem-report.xlsx`) a pošli ho.

## Najprv rýchlo skontroluj

- [ ] StreamPhone na počítači beží (jeho ikona je v oznamovacej oblasti alebo v lište).
- [ ] Telefón aj počítač sú pripojené k rovnakému routeru a telefón nie je na Wi-Fi pre hostí.
- [ ] V aplikácii na počítači je na karte **Pripojenie** zapnuté **Povoliť Wi-Fi**.
- [ ] Máš najnovšiu verziu na počítači aj v telefóne ([vydania](https://github.com/opdev-271/StreamPhone/releases)).
- [ ] Zatvorenie a nové spustenie StreamPhone na oboch zariadeniach nepomohlo.

## Časté problémy

### 1. Telefón nenájde počítač

1. Prejdi rýchlu kontrolu vyššie, hlavne Wi-Fi pre hostí: tá zariadenia od seba zámerne oddeľuje.
2. Keď karta **Pripojenie** píše, že firewall Windows môže telefón blokovať, klikni na **Povoliť vo firewalle** a potvrď.
3. Keď je počítač vo viacerých sieťach (kábel aj Wi-Fi, VPN, virtuálne počítače), vyber inú adresu v poli **Sieť počítača**; má sa začínať rovnako ako adresa telefónu.
4. Android 17 a novší: aplikácia musí smieť vyhľadávať zariadenia v okolí (Nastavenia → Aplikácie → StreamPhone → Povolenia).
5. Mac: povoľ StreamPhone vyhľadávať zariadenia v miestnych sieťach (Nastavenia systému → Súkromie a bezpečnosť → Miestna sieť).
6. Stále nič? V aplikácii v telefóne ťukni na **Zadať adresu** a opíš adresu a kód z karty **Pripojenie**.

### 2. Windows StreamPhone nenainštaluje alebo nespustí

1. „Systém Windows ochránil váš počítač“: klikni na **Ďalšie informácie** → **Spustiť aj tak**.
2. „Inteligentné riadenie aplikácií zablokovalo aplikáciu“: StreamPhone zatiaľ nie je digitálne podpísaný. Pozri *Smart App Control* v README: počkať na podpísané vydanie, skúsiť staršiu verziu, alebo (opatrne) Smart App Control vypnúť.
3. Zastaviť ho môže aj antivírus; povoľ tam StreamPhone.

### 3. Párovací kód nefunguje

1. Kód platí raz a 10 minút. Klikni na karte **Pripojenie** na **Nový kód** a použi ten nový.
2. Po ôsmich zlých pokusoch sa kód vymení; použi nový, ktorý ukazuje počítač.
3. Opíš ho presne; na veľkosti písmen nezáleží.

### 4. Na počítači sa neobjaví otázka, keď sa telefón chce pripojiť

1. Môže byť za inými oknami; pozri sa na panel úloh alebo do Docku.
2. Naraz sa ukazuje len jedna otázka. Po **Nie** musí rovnaký telefón minútu počkať, kým sa opýta znova.
3. Na Macu sa otázka po 90 sekundách sama zavrie ako nie.

### 5. Telefón sa pripojí, ale tlačidlá nič nerobia

1. Tlačidlo, ktoré spúšťa program, potrebuje správnu cestu pre tvoj počítač; uprav ju na karte **Tlačidlá**.
2. Klávesové skratky idú do okna, ktoré je vpredu; najprv klikni do programu.
3. Niektoré programy spustené ako správca ignorujú klávesy od bežného programu.
4. Mac: povoľ StreamPhone v Nastaveniach systému → Súkromie a bezpečnosť → **Prístupnosť** a **Automatizáciu** pre Spotify a Hudbu.

### 6. Nefunguje pripojenie káblom

1. Zapni v telefóne **Ladenie USB** (Možnosti pre vývojárov) a po pripojení potvrď „Povoliť ladenie USB“.
2. Počítač potrebuje `adb` (Android platform-tools); daj `adb.exe` s jeho dvoma knižnicami do priečinka, kam sa StreamPhone nainštaloval.
3. Skús iný kábel alebo port: niektoré káble len nabíjajú.
4. Wi-Fi nič z toho nepotrebuje a je odporúčaná cesta.

### 7. Widget prehrávača nič neukazuje

1. Windows: prehrávač musí hlásiť, čo hrá, ovládaniu médií vo Windows (Spotify, prehliadače a väčšina prehrávačov to robí).
2. Mac: podporované sú len Spotify a Hudba.
3. Najprv niečo pusti; widget ukazuje len to, čo hrá alebo je pozastavené.

### 8. Obrazovka telefónu zhasína

1. Aplikácia pre Android drží obrazovku rozsvietenú sama.
2. V prehliadači sa po načítaní raz dotkni stránky; keď aj tak zhasína, zapni *Možnosti pre vývojárov → Nevypínať obrazovku* (Android) alebo nastav *Uzamknutie → Nikdy* (iPhone).

### 9. Discord nikoho neukazuje alebo nie mojich priateľov

1. Discord aplikáciám nedáva tvoj zoznam priateľov; StreamPhone vidí len ľudí na serveroch, kde je tvoj vlastný bot, alebo na serveroch so zapnutým widgetom.
2. Stav bota „Chýbajú intenty“: zapni v Developer Portali *Presence Intent* a *Server Members Intent*.
3. Stav bota „Discord odmietol token“: vlož nový token (Reset Token).
4. Mená priateľov píš tak, ako ich ukazuje Discord.

### 10. Aplikácia v telefóne sa sama zatvára

1. Spusti ju znova: riadok dole napíše, prečo sa zatvorila. Ťuknutím skopíruješ podrobnosti; vlož ich do hlásenia.

### 11. Aktualizácia sa nepodarí

1. Stiahni inštalátor zo stránky vydania a spusti ho sám.
2. Keď Windows novú verziu zablokuje (Smart App Control), používaj ďalej tú, ktorú máš.

### 12. Zlý jazyk

1. V aplikácii na počítači vyber jazyk hore vedľa názvu. **Podľa zariadenia** použije jazyk každého zariadenia.

## Hlásenie

Skopíruj, vyplň a pošli. Veľmi pomôžu snímky obrazovky.

```
Verzia StreamPhone na počítači: (karta Pripojenie → Aktualizácie → Nainštalovaná verzia)
Verzia StreamPhone v telefóne: (Android: Nastavenia → Aplikácie → StreamPhone)
Počítač: (Windows 10/11 alebo macOS a jeho verzia)
Telefón: (model a verzia Androidu, alebo iPhone)
Pripojenie: (Wi-Fi / kábel / prehliadač)
Problém zo zoznamu vyššie: 
Čo si urobil(a): (krok za krokom)
Čo sa stalo: (presné chybové hlášky)
Čo si čakal(a): 
Podrobnosti o páde z telefónu: (keď sa aplikácia sama zatvorila)
```

## Kam to poslať

Formulárom dole na stránke StreamPhone: https://opdev.pages.dev/p/streamphone. Vlož hlásenie do správy (alebo prilož vyplnený hárok) a pridaj snímky obrazovky; snímku ide vložiť aj rovno do správy.

Alebo založ novú požiadavku (issue) na GitHube: https://github.com/opdev-271/StreamPhone/issues (prilož snímky obrazovky a vyplnený hárok).
