# StreamPhone

[English](README.md) · **Česky**

Starý Android telefon jako dotykový panel k počítači. Připojuje se USB kabelem nebo přes Wi-Fi. Na počítači běží aplikace s editorem, na telefonu aplikace StreamPhone nebo jen prohlížeč.

> **Windows 11 se zapnutým Smart App Control (Inteligentní řízení aplikací) může StreamPhone odmítnout spustit.** Program zatím není digitálně podepsaný a Smart App Control rozhoduje o každém nepodepsaném souboru zvlášť: na stejném počítači jedna verze běžela a další byla zablokovaná. Když Windows napíše *„Inteligentní řízení aplikací zablokovalo aplikaci, která může být nebezpečná“*, podívej se do části [Smart App Control](#smart-app-control), co se dá dělat. Podepsaná vydání plánujeme. Windows 10 a Windows 11 s vypnutým Smart App Control (což je běžné) se to netýká.

![Domovská stránka ve vzhledu noční obloha](docs/150-home-cs.png)

Co umí:

- **Tlačítka** jako na stream decku: spouštění programů (vybereš je ze seznamu aplikací nainstalovaných v počítači), klávesové zkratky, ovládání hudby a hlasitosti, zamknutí PC. 33 hotových sad tlačítek od pastelových po neonové, cyberpunk, mangu a staré jednobarevné displeje, ozdoby, rámečky a tvary, asi 300 ikon a 70 log aplikací, vlastní ikony, textové klávesy, až 12 sloupců.
- **Přehled**: hodiny, přehrávač s obalem alba, vytížení počítače, procesy s možností ukončení, kalendář.
- **Práce**: časovač soustředění a seznam úkolů.
- **AI nástroje**: relace Claude Code, Codexu a dalších, odpověď na žádost o povolení z telefonu, lokální modely v LM Studiu a Ollamě.
- **Discord**: kdo z tvých přátel je online, co hraje a v jakém hlasovém kanálu sedí, přes vlastního bota nebo widget serveru.
- **Vzhled**: 37 motivů (cyberpunk, anime, retro displeje, útulné…) se scénami a efekty obrazu, animované ikony, tapety, průhledné karty, vlastní písmo, noční režim.
- **Editor** v prohlížeči na PC: rozložení přetahováním, živý náhled telefonu a galerie hotových stránek.
- **Aktualizace**: obě aplikace samy hledají novou verzi na GitHubu; ve Windows ji editor nainstaluje jedním kliknutím.
- **Jazyky**: angličtina, čeština, slovenština, němčina, polština, španělština a francouzština.

| | |
|---|---|
| ![Stránka tlačítek se sadou cukrová vata a logy aplikací](docs/150-pastel-cs.png) | ![Stejná tlačítka se sadou neon](docs/150-neon-cs.png) |
| Stránka tlačítek se sadou cukrová vata a logy aplikací | Stejná tlačítka se sadou neon |
| ![Hotová stránka: stream](docs/150-stream-cs.png) | ![Editor na PC: výběr sady tlačítek s živým náhledem telefonu](docs/150-keys-editor-cs.png) |
| Hotová stránka: stream | Editor na PC: výběr sady tlačítek s živým náhledem telefonu |

![Relace Claude Code se žádostí o povolení](docs/150-ai-cs.png)

| Počítač | Telefon | Kabelem | Přes Wi-Fi |
|---|---|---|---|
| Windows 10 64bit a novější | Android 8 a novější | ano | ano |
| Windows | iPhone (v Safari; aplikace přijde později) | ne | ano |
| macOS 11 a novější (zkouší se, viz [macOS](#macos)) | Android 8 a novější, iPhone v Safari | ano | ano |

Linux zatím podporovaný není.

Stav: raná verze. Vyvíjeno a zkoušeno na Windows 11 s emulátorem Androidu; na skutečném telefonu s Androidem 8 zatím neověřeno. Napojení na Claude Code, Codex, LM Studio, Ollamu a Discord je ověřené proti simulovaným datům.

## Instalace

Potřebuješ dva soubory z [vydání](https://github.com/opdev-271/StreamPhone/releases): `StreamPhone_x.y.z_x64-setup.exe` pro počítač a `StreamPhone-x.y.z.apk` pro telefon. Najdeš je u vydání pod **Assets**. Postup platí pro verzi 1.4.1 a novější.

### 1. Počítač (Windows 10 nebo 11)

1. Stáhni `StreamPhone_x.y.z_x64-setup.exe` a spusť ho.
2. **Když Windows ukáže „Systém Windows ochránil váš počítač“** (SmartScreen): klikni na **Další informace** a pak na **Přesto spustit**. Objevuje se to, protože instalátor zatím není digitálně podepsaný.
3. **Když Windows napíše, že aplikaci zablokovalo Inteligentní řízení aplikací (Smart App Control)**, přečti si část [Smart App Control](#smart-app-control) níže. Tady žádné „přesto spustit“ není.
4. Projdi instalátorem. Ke konci se Windows zeptá **„Chcete této aplikaci povolit, aby prováděla změny na vašem zařízení?“** pro *Network Command Shell*: odpověz **Ano**. To instalátor přidává pravidlo do firewallu, které pustí dovnitř tvůj telefon. Když dáš Ne, nic se nerozbije; pravidlo jde přidat později (bod 3 v řešení potíží).
5. StreamPhone otevře okno s editorem a dá ikonu do oznamovací oblasti (vedle hodin). Zavřením okna se neukončí.
6. Otevři záložku **Připojení** a zkontroluj, že je zapnuté **Povolit Wi-Fi**. Čerstvá instalace ho má zapnuté; instalace aktualizovaná ze starší verze si nechává, co měla.

### 2. Telefon (Android 8 a novější)

1. V telefonu stáhni `StreamPhone-x.y.z.apk` a otevři ho.
2. Android se zeptá na povolení instalace z tohoto zdroje (prohlížeč nebo správce souborů): povol ho a klepni na **Instalovat**. Když Play Protect varuje před neznámou aplikací, zvol **Přesto nainstalovat**.
3. Otevři StreamPhone. **Na Androidu 17 a novějším** se zeptá na vyhledávání a připojování k zařízením v okolí: klepni na **Povolit**. Bez toho Android aplikaci nepustí k ničemu na Wi-Fi.

### 3. Propojení

Telefon i počítač musí být připojené ke stejnému routeru. Počítač může být na síťovém kabelu a telefon na Wi-Fi.

1. V aplikaci v telefonu se počítač objeví sám jako zelené tlačítko se svým jménem. Klepni na něj.
2. Na počítači vyskočí otázka: *„Telefon … se chce připojit k tomuto počítači. Povolit?“* Klikni na **Ano**.
3. Na telefonu se objeví dashboard. Od teď se telefon připojí sám, kdykoli jsou oba zapnuté.

Další způsoby párování, kdyby ti vyhovovaly víc: **Naskenovat QR kód** v aplikaci a namířit na kód v záložce Připojení, nebo opsat osmimístný kód zobrazený pod QR kódem.

**iPhone** (zatím bez aplikace): naskenuj fotoaparátem QR kód v záložce Připojení, dashboard se otevře v Safari. Nebo otevři adresu, která je tam uvedená, a klepni na **Požádat počítač o povolení**.

### Když telefon počítač nenajde

1. **Stejná síť?** Oba na stejném routeru a telefon ne na Wi-Fi pro hosty: síť pro hosty zařízení od sebe schválně odděluje.
2. **Je Wi-Fi povolená?** Záložka Připojení → **Povolit Wi-Fi** musí být zapnuté.
3. **Firewall.** Když záložka Připojení píše *„Firewall Windows může telefon blokovat“*, klikni na **Povolit ve firewallu** a potvrď Windows Ano. U počítače na síťovém kabelu je to nejčastější příčina, protože Windows takovou síť často vede jako veřejnou.
4. **Počítač ve více sítích** (kabel i Wi-Fi, VPN, virtuální počítače): vyber v záložce Připojení jinou adresu v poli **Síť počítače**; má začínat stejně jako adresa telefonu.
5. **Pořád nic?** V aplikaci v telefonu klepni na **Zadat adresu** a opiš adresu a kód ze záložky Připojení. Když to takhle jde, síť blokuje jen automatické hledání.
6. **Bez Wi-Fi:** jde to i USB kabelem. Zapni na telefonu ladění USB a připoj ho; na počítači je potřeba `adb` z [Android platform-tools](https://developer.android.com/tools/releases/platform-tools) (`adb.exe` s jeho dvěma knihovnami ve složce, kam se StreamPhone nainstaloval).

### Smart App Control

Smart App Control (česky Inteligentní řízení aplikací) je funkce Windows 11, která pustí jen aplikace podepsané známým vydavatelem nebo takové, které služba Microsoftu považuje za dobře známé. StreamPhone zatím podepsaný není, takže na počítači, kde je tahle funkce **zapnutá**, může Windows odmítnout spustit instalátor nebo aplikaci: *„Inteligentní řízení aplikací zablokovalo aplikaci, která může být nebezpečná“*. Na rozdíl od SmartScreenu nenabízí možnost povolit jednu aplikaci.

- **Jak to zjistit:** Zabezpečení Windows → Řízení aplikací a prohlížečů → Nastavení Inteligentního řízení aplikací. Uvidíš Zapnuto, Vyhodnocování nebo Vypnuto. Blokuje jen „Zapnuto“; hodně počítačů ho má vypnuté a Windows 10 ho nemá vůbec.
- **Když StreamPhone blokuje**, jsou tři cesty, od nejbezpečnější:
  1. **Počkat na podepsané vydání.** Digitální podpis plánujeme; pak Smart App Control StreamPhone pustí.
  2. **Zkusit starší verzi** z [vydání](https://github.com/opdev-271/StreamPhone/releases). Smart App Control posuzuje každý soubor zvlášť, takže starší verze může běžet tam, kde novější ne (aplikace v telefonu s ní funguje stejně).
  3. **Smart App Control vypnout** na stránce výše. Rozmysli si to: chrání celý počítač a na většině verzí Windows nejde znovu zapnout bez obnovení nebo přeinstalace Windows.
- **Může zasáhnout i aktualizaci.** I když jedna verze běží, další může být zablokovaná. Když **Aktualizovat** v editoru selže nebo Windows zablokuje nový instalátor, používej dál verzi, kterou máš, a podívej se na stránku vydání.
- **Co víme:** na jediném počítači, kde se to se zapnutým Smart App Control zkoušelo, verze 1.4.1 a 1.4.2 běžely. U verze 1.5.0 měl jeden build zablokovaného agenta pro příkazovou řádku a instalátor prošel; další build téže verze to měl obráceně, zablokovanou aplikaci i instalátor. Nikdo tedy nemůže slíbit, že konkrétní nepodepsaná verze poběží, dokud vydání nebudou podepsaná.
- **Sestavení ze zdrojů** na takovém počítači nefunguje: Smart App Control blokuje pomocné programy, které si překladač Rustu vytváří. Vydání proto sestavuje GitHub Actions (`.github/workflows/build.yml`).

**Další problémy a jejich řešení** a formulář k vyplnění, když nic nepomůže: [TROUBLESHOOTING.cs.md](TROUBLESHOOTING.cs.md) (ve všech sedmi jazycích) a `StreamPhone-problem-report.xlsx`.

### Aplikace pro Windows

![Aplikace pro Windows](docs/windows-app.png)

- **Okno** je editor: rozložení, vzhled, tlačítka, připojení, vše s živým náhledem telefonu.
- **Zavření okna** aplikaci neukončí, telefon funguje dál. Ukončíš ji přes ikonu v oznamovací oblasti.
- **Spouštět po startu Windows** se zapíná v nabídce téže ikony.
- Součástí instalace je i `streamphone-agent.exe` pro příkazovou řádku (hooky AI nástrojů, běh bez okna).

### Aplikace pro Android

![Aplikace pro Android](docs/android-app.png)

- **Celá obrazovka** bez lišt prohlížeče, displej zůstává zapnutý.
- **Sama najde počítač**: nejdřív kabelem, pak na Wi-Fi adrese, se kterou je spárovaná.
- **Párování**: naskenuje QR kód z editoru (záložka Připojení), nebo zadáš adresu a kód ručně.
- **Tlačítka hlasitosti** listují stránkami.
- **Tlačítko Zpět** otevře obrazovku připojení (změna počítače, zapomenutí Wi-Fi).
- Když je aplikace nainstalovaná, agent ji po připojení kabelu otevře místo prohlížeče.

## Jazyky

Dashboard, editor, aplikace pro Android, nabídka v oznamovací oblasti i instalátor mluví anglicky, česky, slovensky, německy, polsky, španělsky a francouzsky.

- **Výchozí chování**: každé zařízení použije svůj jazyk (telefon jazyk telefonu, editor jazyk prohlížeče), jinak angličtinu.
- **Jeden jazyk pro vše** vybereš v editoru nahoře vedle názvu, nebo `"language": "cs"` v nastavení (`"auto"` vrací výchozí chování).
- **Čerstvá instalace** pojmenuje výchozí stránky a tlačítka v jazyce systému. Názvy, které si napíšeš sám, se nepřekládají.
- Aplikace pro Android se řídí jazykem telefonu (obrazovka připojení); dashboard uvnitř nastavením výše.

Překlady jsou v `ui/src/lib/strings.ts`, `ui/src/editor/strings.ts`, `crates/agent/src/lang.rs` a `android/app/src/main/res/values-*`. Texty v kódu jsou česky a slouží zároveň jako klíče.

## Jak to funguje

- `crates/agent` – agent na PC (Rust). Servíruje UI, posílá data přes WebSocket a vykonává akce. Poslouchá jen na `127.0.0.1`.
- `crates/app` – aplikace pro Windows (Tauri): agent v okně, ikona v oznamovací oblasti, instalátor.
- `android` – aplikace pro Android (Java, WebView).
- `ui` – rozhraní telefonu (Svelte 5 + TypeScript). Při sestavení se vloží do agenta.
- Kabelem: agent sám najde `adb`, a když připojíš telefon, přesměruje mu svůj port (`adb reverse`) a otevře na něm dashboard.
- Přes Wi-Fi: agent nabídne dashboard na adrese počítače v místní síti, jen spárovaným telefonům.

## Spuštění ze zdrojů

Potřebuješ Node.js, Rust a Android platform-tools (`adb`).

```powershell
cd ui; npm install; npm run build; cd ..
cargo run -p streamphone-agent
```

Dashboard je pak na `http://localhost:47800/` (na PC i na telefonu připojeném kabelem) a editor vzhledu na `http://localhost:47801/` (jen na PC).

Na telefonu zapni **Možnosti pro vývojáře → Ladění USB** a po připojení potvrď dotaz „Povolit ladění USB“. V Chromu pak přes nabídku **Přidat na plochu** získáš celoobrazovkovou aplikaci.

## Připojení přes Wi-Fi

**Android:** naskenuj QR kód v aplikaci StreamPhone. **iPhone:** naskenuj ho fotoaparátem, dashboard se otevře v Safari. Přes *Sdílet → Přidat na plochu* pak získáš aplikaci přes celou obrazovku; iOS jí drží úložiště odděleně od Safari, takže se páruje zvlášť: opiš kód zobrazený pod QR kódem. Takhle se dá spárovat každý telefon. iPhone na obyčejném http stránka neudrží vzhůru, proto si na dobu, kdy slouží jako panel, nastav *Nastavení → Zobrazení a jas → Uzamčení → Nikdy*. **Cesta přes iPhone zatím nebyla vyzkoušena na skutečném iPhonu.**

Čerstvá instalace má Wi-Fi zapnutou a instalátor přidá pravidlo do firewallu (Windows se jednou zeptá na oprávnění správce), takže není co nastavovat: otevři aplikaci v telefonu, klepni na jméno počítače a na počítači potvrď otázku. Bez toho potvrzení, párovacího kódu nebo dřívějšího spárování se nikdo nepřipojí. Instalace z doby před 1.4.1 si nechávají své nastavení; Wi-Fi se přepíná v editoru v záložce **Připojení** (nebo `"wireless"` v nastavení). Párování QR kódem:

1. Zapni **Povolit Wi-Fi**. Editor ukáže QR kód.
2. Naskenuj ho fotoaparátem telefonu, který je ve stejné síti. Dashboard se otevře a telefon se spáruje.
3. Přes nabídku prohlížeče **Přidat na plochu** si z něj udělej celoobrazovkovou aplikaci.

Jak je to zabezpečené:

- **Párování**: QR kód nese jednorázový kód (platí 10 minut, po osmi špatných pokusech se zahodí). Telefon ho vymění za vlastní tajemství a to už se po síti neposílá: při každém připojení jím telefon jen podepíše náhodnou výzvu.
- **Bez spárování nic**: nespárované zařízení v síti nedostane nastavení ani data a nemůže mačkat tlačítka.
- **Zrušení**: v záložce Připojení jde telefon odebrat, odpojí se do několika vteřin. Stejně rychle zabere vypnutí Wi-Fi.
- **Jen místní síť**: agent poslouchá pouze na soukromé adrese počítače (192.168.x.x, 10.x.x.x, 172.16–31.x.x), nikdy na veřejné. Editor a příjem událostí z AI nástrojů zůstávají dostupné jen z počítače samotného.
- **Co telefon nesmí**: stejně jako po kabelu může tlačítka jen mačkat. Co tlačítko spustí, jde změnit pouze z PC.
- **Spojení není šifrované.** Ochrání před ostatními zařízeními v domácí síti, ne před někým, kdo dokáže provoz v síti odposlouchávat nebo měnit. Používej ho v síti, které věříš, ne na veřejné Wi-Fi. Obrázky tapet a obalů alb jsou dostupné i bez spárování.

Windows se při prvním zapnutí zeptá, jestli má StreamPhone povolit v síti: povol ho pro **soukromé** sítě. Spárované telefony jsou v `devices.json` vedle nastavení.

Když router přidělí počítači jinou adresu, aplikace pro Android ho najde sama, asi do minuty: počítač jí dokáže, že zná spárování. Prohlížeč (iPhone) si spárování pamatuje pro každou adresu zvlášť a musí se spárovat znovu; vyhneš se tomu, když počítači v routeru nastavíš pevnou adresu.

**Log** aplikace pro Windows je `streamphone.log` vedle nastavení (předchozí část je `streamphone.old.log`). Přilož ho k hlášení problému. Nejsou v něm obsahy tlačítek, texty úkolů ani tokeny, ale jsou v něm názvy spárovaných telefonů, jejich místní adresy a cesty na tvém počítači.

Přes Wi-Fi prohlížeč nedovolí stránce držet displej zapnutý běžnou cestou. Dashboard to obchází přehráváním nepatrného tichého videa, které se spustí po prvním dotyku. Kdyby displej přesto zhasínal, zapni na telefonu `Možnosti pro vývojáře → Nevypínat obrazovku` při nabíjení.

## Aktualizace

Obě aplikace se samy dívají, jestli na GitHubu nevyšel novější StreamPhone; o počítači ani telefonu nic neposílají, je to jeden dotaz na veřejný seznam vydání.

- **Počítač:** při spuštění a pak každých 6 hodin. Když vyjde nová verze, editor ji ukáže nahoře s tlačítkem **Aktualizovat**: instalátor se stáhne z GitHubu, ověří se podle otisku, který k němu GitHub zveřejňuje (bez něj se nespustí), a spustí se; StreamPhone se zavře a instalátor ho nahradí, nastavení zůstanou. **Stránka vydání** místo toho otevře vydání v prohlížeči. Na záložce **Připojení** je vypínač automatické kontroly, tlačítko **Zkontrolovat teď** a volba betaverzí.
- **Telefon (aplikace pro Android):** při spuštění, nejvýš jednou za hodinu. Nová verze ukáže okno s **Aktualizovat**, **Později** a **Tuhle verzi přeskočit**. Aktualizovat stáhne APK z GitHubu, ověří ho podle otisku z GitHubu a nainstaluje přes starou verzi; spárování zůstane. Android poprvé chce povolit, že StreamPhone smí instalovat aplikace, a může chtít aktualizaci potvrdit. Aplikace se pak zavře, stačí ji znovu otevřít. (Verze před 1.6.0 místo toho otevřou stažení v prohlížeči.)
- **Které verze:** kdo má stabilní verzi, dostane nabídku jen stabilních; kdo už má betu, i dalších bet. Na počítači jde nastavit vždy nebo nikdy.
- Aktualizaci instaluje Windows jako každé stažení, takže na ni platí Smart App Control stejně (viz [Smart App Control](#smart-app-control)).

## macOS

> **Zkouší se.** Aplikace pro Mac se sestavuje na Macu jedním skriptem a zatím nevyšla. Její části pro macOS ještě nikdy neběžely na skutečném Macu; dej prosím vědět, co nefunguje.

### Sestavení

Na Macu s macOS 11 nebo novějším:

1. Nainstaluj **Xcode Command Line Tools** (`xcode-select --install` v Terminálu), **Rust** z <https://rustup.rs> a **Node.js** 20 nebo novější z <https://nodejs.org>.
2. Stáhni zdrojový kód (tenhle repozitář; dokud se aplikace pro Mac zkouší, větev `v1.6`) a otevři Terminál v jeho složce.
3. Spusť `bash scripts/build-mac.sh`. Sestaví rozhraní, agenta i aplikaci a do složky `vydani` dá `StreamPhone_x.y.z_aarch64.dmg` (Apple silicon) nebo `…_x64.dmg` (Intel). `bash scripts/build-mac.sh universal` udělá jednu aplikaci pro oba procesory.

### Instalace a spuštění

1. Otevři `.dmg` a přetáhni **StreamPhone** do **Aplikací**.
2. Spusť ji z Aplikací. StreamPhone sestavený na tvém vlastním Macu se otevře rovnou. **Stažený** z internetu zatím není podepsaný ověřeným vývojářem, takže ho macOS napoprvé odmítne: otevři **Nastavení systému → Soukromí a zabezpečení**, sjeď dolů ke zprávě o StreamPhone a klikni na **Přesto otevřít**. Když macOS místo toho napíše, že je aplikace „poškozená“, spusť jednou v Terminálu `xattr -dr com.apple.quarantine /Applications/StreamPhone.app`.
3. Otevře se okno s editorem a v liště nahoře se objeví ikona. Zavřením okna StreamPhone neskončí; klik na jeho ikonu v Docku okno vrátí, **Ukončit** je v nabídce ikony v liště.
4. **Povol**, na co se macOS zeptá:
   - *„Povolit aplikaci StreamPhone vyhledávat zařízení v místních sítích?“* (macOS 15 a novější): ano. macOS se nezeptá vždy; když telefon Mac najde a připojí se, není potřeba nic dalšího. Když ne, podívej se do `Nastavení systému → Soukromí a zabezpečení → Místní síť` a StreamPhone tam zapni.
   - *„Přijímat příchozí síťová připojení?“* (jen se zapnutým firewallem macOS): **Povolit**.
   - **Automatizace** pro Spotify a Hudbu, pokud se macOS zeptá, když je tlačítko poprvé ovládá (na macOS 15.4 a novějším to obvykle není potřeba).
   - **Zpřístupnění** pro klávesové zkratky a zamknutí: `Nastavení systému → Soukromí a zabezpečení → Zpřístupnění`, zapni StreamPhone.
5. Telefon připoj stejně jako u Windows: aplikace pro Android Mac najde sama; klepni na něj a na Macu potvrď otázku tlačítkem **Yes** (bez odpovědi se po 90 vteřinách sama zavře jako ne).

### Co jak funguje

| Funkce | Jak je udělaná | Poznámka |
|---|---|---|
| Spouštění | `open` | název aplikace (`"Safari"`), cesta nebo odkaz |
| Klávesové zkratky | AppleScript | `ctrl`, `shift`, `alt` (Option), `win` nebo `cmd` (Command) |
| Přehrávač | systémové „Právě hraje“ přes `osascript` (macOS 15.4 a novější); jinak AppleScript | cokoli, co hraje, i video v prohlížeči; na starším macOS jen Spotify nebo Hudba; bez obalu alba |
| Hlasitost, ztlumení | AppleScript | výstupy bez softwarové hlasitosti (HDMI) nejdou |
| Zamknutí | zkratka Ctrl-Cmd-Q | |
| Vypnutí displeje | `pmset displaysleepnow` | |
| Telefon žádá o připojení | okno s otázkou na Macu | |
| Firewall, aktualizace jedním kliknutím | na Macu ne | editor místo toho odkáže na stránku vydání |
| Počítač, procesy, časovač, úkoly, AI, Discord, Wi-Fi | společný kód | |

Nastavení je v `~/Library/Application Support/StreamPhone/config.json`. Cesty ve výchozích tlačítkách jsou pro Windows, na Macu si je uprav v editoru. Pro připojení kabelem se `adb` hledá v `~/Library/Android/sdk/platform-tools` a na `PATH` (např. `brew install android-platform-tools`).

## Nastavení

Stránky, widgety a tlačítka jsou v `%APPDATA%\StreamPhone\config.json` (vytvoří se při prvním spuštění z `crates/agent/default-config.json`). Změny se po uložení souboru projeví na telefonu samy, do vteřiny. Soubor s chybou agent ignoruje a nechá platit předchozí nastavení (chybu zapíše do logu). Když je v souboru chyba už při spuštění, StreamPhone řekne, kde. Otevřený editor si změny v souboru převezme sám. Restart je potřeba jen při změně `port`.

Stránka je mřížka 12 × 6, widget má pozici `x`, `y` a velikost `w`, `h`. Typy widgetů: `clock`, `media`, `system`, `deck`, `timer`, `todo`, `processes`, `calendar`, `ai`, `models`, `discord`.

Akce tlačítek (`action.do`):

| Akce | Parametry |
|---|---|
| `launch` | `target` (program, soubor, URL nebo odkaz jako `spotify:`), volitelně `args`. V editoru se nainstalovaná aplikace vybírá ze seznamu a sem se zapíše `shell:AppsFolder\…`: položka aplikace v nabídce Start, včetně aplikací ze Storu. |
| `keys` | `combo`, např. `ctrl+shift+esc` |
| `media.play_pause`, `media.next`, `media.prev` | – |
| `audio.mute_toggle`, `audio.set_volume` | `level` 0–1 |
| `system.lock`, `display.off` | – |
| `timer.toggle` | start / pauza časovače; volitelně `focus` a `rest` v minutách |
| `timer.reset`, `timer.skip` | – |

`launch` a `keys` jdou spustit jen z konfigurace na PC. Telefon posílá pouze číslo tlačítka, nikdy příkaz.

## Widgety pro práci

| Widget | Co dělá | `config` |
|---|---|---|
| `timer` | Časovač soustředění: po bloku práce sám spustí přestávku, po přestávce čeká. Na konci každé fáze telefon zavibruje. | `focus` (minuty, výchozí 25), `rest` (výchozí 5) |
| `todo` | Seznam úkolů. Přidáváš a odškrtáváš je na telefonu, ukládají se do `todos.json` vedle nastavení. | `title` |
| `processes` | Programy, které nejvíc vytěžují procesor nebo paměť. Program ukončíš dvěma klepnutími (řádek, pak „Ukončit“). | `sort` (`cpu` nebo `mem`), `kill` (`false` ukončování zakáže) |
| `calendar` | Měsíční kalendář s dnešním dnem. Události zatím neumí. | `weekStart` (`monday` nebo `sunday`) |

Časovač běží v agentovi, takže přežije odpojení telefonu; po restartu agenta začíná znovu. Ukončit jde jen program, který agent právě v seznamu ukazuje, a nikdy systémové procesy Windows ani agent sám.

## AI nástroje na telefonu

Widget `ai` ukazuje běžící relace Claude Code, Codexu a dalších nástrojů (každá má štítek, odkud je): projekt, zadání, co právě dělá a jestli pracuje, čeká na tebe, nebo skončil. Když relace skončí nebo se na něco ptá, telefon zavibruje. Žádost o povolení nástroje jde zodpovědět přímo na telefonu tlačítky **Povolit** a **Zamítnout**.

Claude Code o sobě dává vědět přes hooky. Přidej tohle do `%USERPROFILE%\.claude\settings.json` (sluč s tím, co tam už máš) a spusť Claude Code znovu. Stejný text ti připraví editor, když v záložce Rozložení vybereš widget AI relace.

```json
{
  "hooks": {
    "SessionStart":     [{ "hooks": [{ "type": "http", "url": "http://127.0.0.1:47801/api/hook", "timeout": 5 }] }],
    "UserPromptSubmit": [{ "hooks": [{ "type": "http", "url": "http://127.0.0.1:47801/api/hook", "timeout": 5 }] }],
    "PreToolUse":       [{ "hooks": [{ "type": "http", "url": "http://127.0.0.1:47801/api/hook", "timeout": 5 }] }],
    "PostToolUse":      [{ "hooks": [{ "type": "http", "url": "http://127.0.0.1:47801/api/hook", "timeout": 5 }] }],
    "Notification":     [{ "hooks": [{ "type": "http", "url": "http://127.0.0.1:47801/api/hook", "timeout": 5 }] }],
    "Stop":             [{ "hooks": [{ "type": "http", "url": "http://127.0.0.1:47801/api/hook", "timeout": 5 }] }],
    "SessionEnd":       [{ "hooks": [{ "type": "http", "url": "http://127.0.0.1:47801/api/hook", "timeout": 5 }] }],
    "PermissionRequest": [{ "hooks": [{ "type": "http", "url": "http://127.0.0.1:47801/api/hook", "timeout": 60 }] }]
  }
}
```

Jak funguje Povolit / Zamítnout:

- Žádost o povolení počká na odpověď z telefonu, výchozích 45 sekund (`wait` ve widgetu, 5–300). Po tu dobu se dotaz v okně Claude Code neukáže. Když odpověď nepřijde, zeptá se Claude Code jako obvykle.
- Čeká se jen tehdy, když je widget na některé stránce, má povolené odpovídání a nějaký telefon ho právě zobrazuje. Jinak se Claude Code ptá hned ve svém okně.
- `"approve": false` ve widgetu odpovídání vypne, telefon pak relace jen sleduje. Stejně tak stačí vynechat hook `PermissionRequest`.
- Klepnutím na Povolit pouštíš příkaz na svém počítači, proto telefon ukazuje celý příkaz nebo soubor, o který jde, ať je jakkoli dlouhý; tlačítka jsou až za ním. Na příkaz delší než 4000 znaků se telefon neptá, zeptá se Claude Code ve svém okně.
- Události přijímá port editoru, který se do telefonu nepřesměrovává. Telefon tedy nemůže relaci ani žádost podvrhnout, jen odpovědět na tu, kterou agent sám zobrazil.
- Když agent neběží, hooky tiše selžou a Claude Code pracuje dál beze změny.

Spotřebu a limity předplatného widget neukazuje, Claude Code je přes hooky neposkytuje.

### Codex

Codex neumí HTTP hooky, spouští program. Agent k tomu má příkaz `hook`, který událost převezme ze standardního vstupu a předá běžícímu agentovi. Ulož jako `%USERPROFILE%\.codex\hooks.json` (cestu k agentovi uprav; přesný text s tvou cestou připraví editor):

```json
{
  "hooks": {
    "SessionStart":     [{ "hooks": [{ "type": "command", "command": "\"C:\\cesta\\streamphone-agent.exe\" hook --source codex", "timeout": 5 }] }],
    "UserPromptSubmit": [{ "hooks": [{ "type": "command", "command": "\"C:\\cesta\\streamphone-agent.exe\" hook --source codex", "timeout": 5 }] }],
    "PreToolUse":       [{ "hooks": [{ "type": "command", "command": "\"C:\\cesta\\streamphone-agent.exe\" hook --source codex", "timeout": 5 }] }],
    "PostToolUse":      [{ "hooks": [{ "type": "command", "command": "\"C:\\cesta\\streamphone-agent.exe\" hook --source codex", "timeout": 5 }] }],
    "Stop":             [{ "hooks": [{ "type": "command", "command": "\"C:\\cesta\\streamphone-agent.exe\" hook --source codex", "timeout": 5 }] }],
    "SessionEnd":       [{ "hooks": [{ "type": "command", "command": "\"C:\\cesta\\streamphone-agent.exe\" hook --source codex", "timeout": 5 }] }]
  }
}
```

Jednodušší varianta, která hlásí jen dokončení odpovědi, je jeden řádek v `%USERPROFILE%\.codex\config.toml`:

```toml
notify = ["C:\\cesta\\streamphone-agent.exe", "report", "--source", "codex"]
```

U Codexu telefon relace jen sleduje. Povolit / Zamítnout funguje pouze pro Claude Code.

### Ostatní nástroje

Cokoli dalšího (Aider, Gemini CLI, Cursor, vlastní skripty) se ohlásí příkazem `report`. Jméno za `--source` si zvolíš sám a ukáže se na telefonu jako štítek:

```powershell
streamphone-agent report --source aider --status working --title "Refaktoring košíku"
```

```powershell
streamphone-agent report --source aider --status done --detail "Hotovo, 3 soubory"
```

| Volba | Význam |
|---|---|
| `--status` | `working`, `waiting` (čeká na tebe), `done`, `idle`, `end` (odebrat z přehledu) |
| `--title`, `--detail` | zadání a řádek pod ním |
| `--session` | rozliší víc relací téhož nástroje; bez ní má nástroj jednu |
| `--cwd` | složka projektu; výchozí je ta, ze které příkaz běží |

Nástroj s hooky, který posílá událost jako JSON na standardní vstup, napojíš přes `streamphone-agent hook --source jmeno`. Agent rozumí názvům událostí Claude Code a Codexu a několika obdobným (`BeforeTool`, `AfterTool`, `beforeShellExecution`, `stop`…).

Oba příkazy vždy skončí úspěšně a mlčí, když agent neběží, takže nástroj, který je volá, nikdy nezdrží ani nerozbijí. Totéž jde poslat i přímo: `POST http://127.0.0.1:47801/api/event` s JSON tělem `{ "source", "status", "title", "detail", "session", "cwd" }`.

### Lokální modely

Widget `models` ukazuje, které lokální servery modelů běží a co mají v paměti:

| Server | Jak se zjišťuje | Co je vidět |
|---|---|---|
| LM Studio (`lmstudio`) | `GET /api/v1/models`, u starších verzí `/api/v0/models` | modely v paměti, kvantizace, velikost, počet na disku |
| Ollama (`ollama`) | `GET /api/ps` a `/api/tags` | modely v paměti, kvantizace, velikost, počet na disku |
| cokoli kompatibilního s OpenAI (`openai`) | `GET /v1/models` | nabízené modely |

Bez nastavení sleduje LM Studio na `http://127.0.0.1:1234` a Ollamu na `http://127.0.0.1:11434`. Další servery (llama.cpp, Jan, KoboldCpp, LocalAI, vLLM, text-generation-webui) přidáš v editoru nebo ručně:

```json
{ "id": "ai-models", "type": "models", "x": 7, "y": 0, "w": 5, "h": 6,
  "config": { "hideOffline": false, "servers": [
    { "name": "LM Studio", "url": "http://127.0.0.1:1234", "kind": "lmstudio" },
    { "name": "llama.cpp", "url": "http://127.0.0.1:8080", "kind": "openai" } ] } }
```

Jen adresy `http://`, bez přihlašování. Pokud máš v LM Studiu zapnuté tokeny, widget ho uvidí jako vypnuté. Načítat a uvolňovat modely z telefonu zatím nejde.

## Discord

Widget `discord` ukazuje, kdo je online: stav (online, nepřítomen, nerušit), co kdo hraje a v jakém hlasovém kanálu sedí. Přátele, které vyjmenuješ, řadí nahoru, zvýrazní je a zavibruje, když některý přijde.

### Proč neukazuje rovnou tvůj seznam přátel

Tohle zatím nefunguje tak, jak bychom chtěli. **Discord cizím aplikacím tvůj seznam přátel nedává.** Smí ho číst jen hry postavené na Discord Social SDK, a to až po schválení Discordem (oprávnění `relationships.read`). Šlo by se k němu dostat přihlášením tokenem tvého vlastního účtu, ale to je takzvaný „self-bot“, který podmínky Discordu zakazují, a Discord za to může účet zablokovat. StreamPhone to nedělá.

Zbývají dvě cesty, které Discord dovoluje, a obě vidí **servery**, ne tvůj seznam přátel:

| | Vlastní bot (doporučeno) | Widget serveru |
|---|---|---|
| Koho uvidíš | všechny na serverech, kde je bot | jen ty, kdo jsou právě online, nejvýš 100 |
| Přátelé offline | ano, šedě | ne |
| Nastavení | jednou vytvořit bota (5 minut) a pozvat ho na server | správce serveru zapne widget |
| Přátelé bez společného serveru | nejsou vidět | nejsou vidět |

Kamarád se tedy ukáže, jen když je na serveru s tvým botem (nebo na serveru se zapnutým widgetem). Nejjednodušší je založit malý soukromý server pro sebe a přátele a pozvat tam bota.

### Vlastní bot

1. V aplikaci na počítači vyber widget Discord (záložka Rozložení) a klikni na **Otevřít Developer Portal**, nebo jdi na <https://discord.com/developers/applications>. Přihlas se svým Discordem a klikni na **New Application**; pojmenuj ji třeba StreamPhone.
2. Vlevo otevři **Bot**. Zapni **Presence Intent** a **Server Members Intent** a ulož změny.
3. Na stejné stránce klikni na **Reset Token**, token zkopíruj, vlož ho v nastavení widgetu do pole **Token bota** a klikni na **Uložit**. Nikomu ho neposílej: kdo ho má, ovládá bota.
4. Stav se změní na *Připojen*. Klikni na **Pozvat bota na server** a vyber server, kde jsou tví přátelé (potřebuješ tam právo *Spravovat server*; na vlastním serveru ho máš).
5. Do pole **Jména** napiš přátele: uživatelské jméno, zobrazované jméno nebo přezdívku na serveru.

Token zůstává v počítači v `%APPDATA%\StreamPhone\discord-bot.json` (jako prostý text, podobně jako heslo uložené v souboru), nikdy v `config.json` a nikdy v telefonu. Bot nemá žádná oprávnění: nic nepíše ani nemaže, jen vidí, kdo je online. **Odebrat bota** v editoru smaže token z počítače; samotného bota zrušíš smazáním aplikace v Developer Portalu.

Když stav hlásí *Chybí intenty*, vynechal jsi krok 2. *Discord odmítl token* znamená, že token byl mezitím resetovaný nebo je špatně vložený: vlož nový.

### Widget serveru (bez bota)

1. Správce serveru zapne `Nastavení serveru → Widget → Povolit widget serveru`.
2. Na stejné stránce je **ID serveru**. To zadej ve widgetu do části **Servery**.

```json
{ "id": "social-discord", "type": "discord", "x": 0, "y": 0, "w": 4, "h": 6,
  "config": { "servers": ["290926798626999250"], "friends": ["adam", "Zuzka"], "onlyFriends": false, "notify": true } }
```

| Volba | Význam |
|---|---|
| `servers` | až pět ID serverů se zapnutým widgetem (pro servery, kde je bot, není potřeba) |
| `friends` | jména tak, jak je Discord ukazuje (na velikosti písmen nezáleží) |
| `onlyFriends` | ukázat jen vyjmenované přátele |
| `notify` | zavibrovat, když přítel přijde (výchozí zapnuto) |

Omezení widgetu serveru dané Discordem: ukáže nejvýš 100 lidí, obnovuje se zhruba jednou za minutu a nevidí lidi offline ani ty, kdo se tváří jako offline. Agent se ptá jen tehdy, když je widget na některém telefonu vidět, jednou za 30 vteřin. Bot po připojení sleduje změny průběžně. Počítač v obou případech potřebuje internet; telefon ne, profilové obrázky mu předá agent.

Ztlumení mikrofonu nebo sluchátek v Discordu jde tlačítkem s akcí `keys`: v Discordu nastav zkratku v `Nastavení → Klávesové zkratky` a tlačítku dej stejnou.

## Noční režim

```json
"night": { "enabled": true, "from": "22:00", "to": "07:00", "dim": 0.5, "red": true, "page": "clock" }
```

V daném čase dashboard ztmavne (`dim` 0–1), s `red` svítí jen červeně a s `page` se při setmění přepne na zvolenou stránku.

## Editor

**Hotové stránky:** tlačítko **+** vedle stránek otevře galerii se stránkami pro střih videa (Premiere Pro, DaVinci Resolve), After Effects, stream, programování, schůzky v Teams, hudbu, hraní a přehled počítače. Přidaná stránka je obyčejná stránka, takže na ní jde změnit každé tlačítko i widget. Zkratky odpovídají výchozímu nastavení programů ve Windows; stránka pro stream mačká F13–F24, které si v OBS nebo Streamlabs přiřadíš k akcím.

Na `http://localhost:47801/` je editor s živým náhledem telefonu: rozložení (widgety se přetahují přímo v náhledu, velikost se mění tažením za roh, jdou přidávat a mazat, stejně jako stránky), motivy, barvy, karty, tapety (včetně nahrání obrázku), písmo, vzhled jednotlivých stránek, tlačítka (ikona, barva, text, akce, pořadí) a noční režim. Změny se ukládají samy a na telefonu se projeví hned.

Editor běží na vlastním portu, který se do telefonu nepřesměrovává. Telefon tak může tlačítka jen mačkat; co tlačítko spustí, jde změnit pouze z PC. Před prvním zásahem editor uloží původní nastavení jako `config.backup.json`. Když v souboru po ruční úpravě zůstala chyba, editor si ho před uložením odloží jako `config.broken.json`.

Vše, co editor umí, jde nastavit i ručně v `config.json`, jak popisuje zbytek této části.

## Vzhled

Vlastní obrázky a písma patří do složky `%APPDATA%\StreamPhone\assets` (vytvoří se sama). V nastavení se na ně odkazuješ jen názvem souboru, např. `"wall.jpg"` nebo `"ikony/obs.png"`.

### Motiv

`theme` je buď název motivu, nebo objekt, který z některého motivu vychází a mění, co potřebuješ:

```json
"theme": {
  "preset": "glass",
  "colors": { "accent": "#ffd166" },
  "background": { "image": "wall.jpg", "fit": "cover", "dim": 0.25, "blur": 0 },
  "card": { "opacity": 0.45, "blur": 2.5, "radius": 3.4, "border": true },
  "font": { "family": "Georgia", "file": "MojePismo.ttf" },
  "gap": 2
}
```

Vestavěné motivy: `cyberpunk` (červená konzole na černé), `hud` (bílá na černé jako technický plakát), `crt` (zelená stará obrazovka), `mecha` (kokpit s výstražnými pruhy), `sakura` (třešňové květy, světlý), `manga` (stránka komiksu, světlý), `twilight` (město za soumraku), `citypop` (pruhované slunce nad mřížkou), `lcd` (šedozelené sklo kapesního diáře, světlý), `lcdnight` (totéž sklo, tmavý), `pocket` (čtyři olivové odstíny kapesní konzole), `backlit` a `amber` (podsvícený displej), `plasma` (oranžová na černé), `onebit` (černá na bílé s pixelovým rastrem), `midnight` (výchozí), `graphite`, `ocean`, `forest`, `sunset`, `rose`, `paper` (světlý), `terminal`, `neon`, `cyber`, `redteam`, `blueteam`, `cotton`, `lavender`, `sage`, `peach`, `nightsky`, `candy`, `mono`, `coffee`, `luxe` (tři bezpečnostní vzhledy: hranaté panely, neproporcionální písmo, mřížka v pozadí), `glass`.

| Část | Položky |
|---|---|
| `colors` | `bg`, `card`, `cardHi`, `line`, `text`, `dim`, `mute`, `accent`, `ok`, `warn`, `bad` |
| `background` | `image` (soubor nebo URL), `fit` (`cover`, `contain`, `stretch`, `tile`), `dim` 0–1 (ztmavení), `blur` (rozostření), `fill` (barva nebo CSS přechod) |
| `card` | `opacity` 0–1 (průhlednost karet), `blur` (matné sklo pod kartou), `radius` (zaoblení, 0 = hranaté), `border`, `depth` (lesk a stín) |
| `font` | `family` (písmo v telefonu), `file` (soubor `.ttf`, `.otf`, `.woff`, `.woff2`) |
| `gap` | mezera mezi widgety |
| `fx` | co dává motivu charakter. `scene`: kresba za widgety (`kanji`, `hud`, `tube`, `hazard`, `retrowave`, `dither`, `sakura`, `speedlines`, `twilight`, `none`); je vidět v mezerách a přes průhledné karty, vlastní tapeta ji nahradí. `overlay`: efekt přes celý obraz (`scanlines`, `crt`, `lcd` pixely displeje, `halftone`, `grain`, `none`). `corners`: rohy karet (`plain`, `cut` zkosené, `brackets` rohové značky). `ink`: tlustý obrys s tvrdým stínem. `bezel`: silný obrys s tenkou linkou uvnitř jako na starém displeji. `glow` 0–1: záře textu. `labels`: jak se píšou nadpisy widgetů (`plain`, `slashes`, `brackets`, `dashes`, `prompt`). `motion`: `false` zastaví padající lístky a podobně, pro pomalý telefon. |

Vlastní pojmenované motivy si ulož do `themes` a používej je názvem:

```json
"themes": { "moje": { "preset": "neon", "card": { "radius": 1 }, "gap": 3 } },
"theme": "moje"
```

### Stránka

Stránka může mít vlastní motiv (`"theme": "paper"`, nahradí globální celý) a vlastní tapetu (`"background": "hory.jpg"` nebo objekt jako výše; `null` tapetu vypne). `"icons"` v kořeni nastavení řídí animované ikony na tlačítkách: `{ "animate": false }` je vypne, `{ "mode": "loop" }` je nechá hýbat se samy jedna po druhé (jinak se pohnou při stisknutí). `"dots": false` v kořeni nastavení skryje tečky stránek.

### Widget

Každý widget může mít `style`:

```json
{ "id": "home-system", "type": "system", "x": 9, "y": 0, "w": 3, "h": 4,
  "style": { "background": "#000000", "opacity": 0.75, "accent": "#ff6fa3", "text": "#ffffff", "radius": 1, "border": false } }
```

Hodiny (`config`): `format` (`"24h"` nebo `"12h"`), `seconds`, `date`, `size`, `weight` (100–900), `color`, `font`, `align` (`left`, `center`, `right`).

Přehrávač (`config`): `artBackground` (`false` vypne obarvení karty rozmazaným obalem alba). Počítač (`config`): `graph` (`false` skryje graf).

Deck (`config`):

| Volba | Význam |
|---|---|
| `pack` | hotová sada s vlastními barvami: `lcd`, `lcdnight`, `pocket` (kapesní konzole), `backlit`, `amber` (jantar), `plasma`, `onebit`, `cyberpunk`, `hud`, `crt`, `mecha`, `sakura`, `manga`, `twilight` (soumrak), `citypop`, `cotton` (cukrová vata), `lavender` (levandule), `sage` (šalvěj), `ocean`, `peach` (broskev), `mint`, `sunset`, `nightsky`, `candy`, `arcade`, `neon`, `cyber`, `terminal`, `retro`, `mono`, `paper`, `coffee`, `luxe`. Dvoubarevné sady střídají světlé a tmavé tlačítko jako šachovnici. |
| `packColors` | `true`: barvy sady mají přednost před barvami nastavenými u jednotlivých tlačítek (nastaví ho tlačítko **Sladit tlačítka s motivem** v editoru) |
| `look` | `icon`, `glyph`, `tinted`, `filled` (viz tabulka tlačítka) |
| `skin` | ozdoba v každém tlačítku: `clouds` (mráčky), `waves`, `hills`, `sparkles`, `bubbles`, `stars`, `hearts`, `petals` (okvětní lístky), `grid`, `scanlines`, `stripes`, `dots`, `halftone` (rastr), `dither` (pixelový rastr), `speedlines`, `hazard` (výstražný pruh), `circuit` |
| `frame` | `bevel` (lesklý rámeček), `outline`, `glow` (neon), `inset`, `double`, `ink` (komiksový obrys), `brackets` (rohové značky), `bezel` (segment displeje: obrys s tenkou linkou uvnitř) |
| `shape` | `rounded`, `squircle`, `circle`, `pill`, `square`, `cut` (dva zkosené rohy) |
| `stroke` | tloušťka čar ikon, např. `1.4` (tenké) až `2.8` (tučné) |
| `iconScale` | velikost ikon v procentech automatické; `iconSize` ji nastaví ve `vmin` |
| `cols`, `rows` | mřížka tlačítek, až 12 sloupců; `rows` drží tlačítka stejně velká bez ohledu na jejich počet |
| `gap` | `tight`, `normal`, `loose` |
| `square` | `true` udrží každé tlačítko čtvercové |
| `labels` | `false` skryje popisky |

Vlastní volby panelu a u každého tlačítka jeho `color`, `look`, `skin` a `frame` mají přednost před sadou. Záložka **Tlačítka** v editoru to všechno ukazuje i s náhledy a galerie pod **+** na záložce Rozložení má hotové mřížky tlačítek od 3 × 2 do 8 × 6.

**Mřížka stránky:** stránka rozkládá widgety na 12 × 6 míst, nebo na jemnější `"grid": "18x9"` či `"24x12"`. Přepnutí v editoru nechá widgety na obrazovce tam, kde byly.

**Ikony:** asi 300 čárových ikon ve skupinách (stream, přehrávání, zvuk, aplikace, systém, úpravy, symboly, šipky, vývoj) a zhruba 70 log aplikací (Discord, Twitch, YouTube, Spotify, Steam, OBS…). Editor v nich umí hledat. Loga jsou ze [Simple Icons](https://simpleicons.org/) (CC0); značky patří svým majitelům.

Tlačítko:

| Položka | Význam |
|---|---|
| `label` | popisek pod ikonou |
| `icon` | název ikony (seznam je v editoru nebo v `ui/src/lib/icons.ts`) |
| `image` | vlastní obrázek místo ikony |
| `text` | velký text místo ikony, např. `"BRB"` nebo `"1"` |
| `caption` | malý nadpisek nad textem, např. `"SCENE"` |
| `dot` | barevná tečka nad textem (např. `"red"` u `LIVE`) |
| `color` | barva ikony nebo textu |
| `look` | `icon` (barevná dlaždice s bílým symbolem), `glyph` (jen symbol), `tinted` (tónované), `filled` (celé barevné) |
| `skin`, `frame` | vlastní ozdoba a rámeček tohoto tlačítka |
| `ink` | barva symbolu a popisku, kde ji vzhled používá |
| `background`, `labelColor` | barva tlačítka a popisku |

Barvy jde všude psát kódem (`#ff453a`) nebo jménem: `red`, `orange`, `yellow`, `green`, `mint`, `teal`, `cyan`, `blue`, `indigo`, `purple`, `pink`, `brown`, `gray`, `graphite`, `white`, `black`.

```json
{ "label": "", "caption": "SCENE", "text": "1", "color": "white", "action": { "do": "keys", "combo": "ctrl+alt+1" } },
{ "label": "", "text": "LIVE", "dot": "red", "look": "tinted", "color": "red", "action": { "do": "keys", "combo": "ctrl+alt+l" } }
```

## Vývoj

```powershell
cargo run -p streamphone-agent   # agent
cd ui; npm run dev   # UI s hot reloadem, /ws se přeposílá na agenta
cargo test
```

Agent do sebe vkládá sestavené UI ze složky `ui/dist`, takže před prvním `cargo build` musí proběhnout `npm run build`.

Instalátor pro Windows (výsledek je v `target/release/bundle/nsis`):

```powershell
cargo build --release -p streamphone-agent
Copy-Item target/release/streamphone-agent.exe crates/app/bin/streamphone-agent-x86_64-pc-windows-msvc.exe
cd crates/app; npx @tauri-apps/cli@2 build
```

Aplikace pro Android (výsledek je v `android/app/build/outputs/apk`); otevřít jde i v Android Studiu:

```powershell
cd android; ./gradlew assembleRelease
```

Vydané APK jsou podepsané jedním konkrétním ladicím klíčem (ale nejsou laditelné). Sestavení si ho bere z `_predani/android-klic/debug.keystore` vedle checkoutu, nebo z `-PstreamphoneKeystore=<cesta>`; bez něj se APK podepíše ladicím klíčem daného počítače, přes vydanou verzi nepůjde nainstalovat a sestavení na to upozorní. Až bude mít projekt vlastní klíč, přijde do `signingConfigs` v `android/app/build.gradle.kts`; aktualizace přes starší instalaci pak bude chtít jednu přeinstalaci.

Šifrované spojení pro Discord potřebuje kompilátor C. Kde není, sestav agenta bez něj (`cargo build --no-default-features`); widget Discord pak hlásí, že Discord není dostupný.

## Licence

[MIT](LICENSE)
