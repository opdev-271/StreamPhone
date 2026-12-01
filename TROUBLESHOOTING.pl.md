# StreamPhone: gdy coś nie działa

[English](TROUBLESHOOTING.md) · [Čeština](TROUBLESHOOTING.cs.md) · [Slovenčina](TROUBLESHOOTING.sk.md) · [Deutsch](TROUBLESHOOTING.de.md) · **Polski** · [Español](TROUBLESHOOTING.es.md) · [Français](TROUBLESHOOTING.fr.md)

Znajdź swój problem poniżej i próbuj kroków po kolei; większość problemów rozwiązują pierwsze dwa. Jeśli nic nie pomoże, wypełnij zgłoszenie na końcu (albo arkusz w `StreamPhone-problem-report.xlsx`) i wyślij je.

## Najpierw szybko sprawdź

- [ ] StreamPhone działa na komputerze (jego ikona jest w obszarze powiadomień albo na pasku menu).
- [ ] Telefon i komputer są podłączone do tego samego routera, a telefon nie jest w sieci Wi-Fi dla gości.
- [ ] W aplikacji na komputerze, w zakładce **Połączenie**, włączone jest **Zezwól na Wi-Fi**.
- [ ] Masz najnowszą wersję na komputerze i w telefonie ([wydania](https://github.com/opdev-271/StreamPhone/releases)).
- [ ] Zamknięcie i ponowne uruchomienie StreamPhone na obu urządzeniach nie pomogło.

## Częste problemy

### 1. Telefon nie znajduje komputera

1. Przejdź szybkie sprawdzenie powyżej, zwłaszcza sieć dla gości: takie sieci celowo oddzielają urządzenia.
2. Jeśli zakładka **Połączenie** pisze, że zapora Windows może blokować telefon, kliknij **Zezwól w zaporze** i potwierdź.
3. Jeśli komputer jest w kilku sieciach (kabel i Wi-Fi, VPN, maszyny wirtualne), wybierz inny adres w polu **Sieć komputera**; powinien zaczynać się tak samo jak adres telefonu.
4. Android 17 i nowszy: aplikacja musi mieć zgodę na wyszukiwanie urządzeń w pobliżu (Ustawienia → Aplikacje → StreamPhone → Uprawnienia).
5. Mac: pozwól StreamPhone wyszukiwać urządzenia w sieci lokalnej (Ustawienia systemowe → Prywatność i ochrona → Sieć lokalna).
6. Nadal nic? W aplikacji w telefonie dotknij **Wpisz adres** i przepisz adres oraz kod z zakładki **Połączenie**.

### 2. Windows nie instaluje lub nie uruchamia StreamPhone

1. „System Windows ochronił ten komputer”: kliknij **Więcej informacji** → **Uruchom mimo to**.
2. „Inteligentna kontrola aplikacji zablokowała aplikację”: StreamPhone nie jest jeszcze podpisany cyfrowo. Zobacz *Smart App Control* w README: poczekaj na podpisane wydanie, spróbuj starszej wersji albo (ostrożnie) wyłącz Smart App Control.
3. Może go zatrzymać też antywirus; zezwól tam na StreamPhone.

### 3. Kod parowania nie działa

1. Kod działa raz i przez 10 minut. Kliknij w zakładce **Połączenie** **Nowy kod** i użyj nowego.
2. Po ośmiu błędnych próbach kod jest wymieniany; użyj nowego, który pokazuje komputer.
3. Wpisz go dokładnie; wielkość liter nie ma znaczenia.

### 4. Na komputerze nie pojawia się pytanie, gdy telefon chce się połączyć

1. Może być za innymi oknami; sprawdź pasek zadań albo Dock.
2. Naraz pokazywane jest tylko jedno pytanie. Po **Nie** ten sam telefon musi odczekać minutę, zanim zapyta ponownie.
3. Na Macu pytanie po 90 sekundach samo się zamyka jako nie.

### 5. Telefon się łączy, ale przyciski nic nie robią

1. Przycisk uruchamiający program potrzebuje poprawnej ścieżki dla twojego komputera; popraw ją w zakładce **Przyciski**.
2. Skróty klawiszowe trafiają do okna na wierzchu; najpierw kliknij w program.
3. Niektóre programy uruchomione jako administrator ignorują klawisze od zwykłego programu.
4. Mac: zezwól StreamPhone w Ustawieniach systemowych → Prywatność i ochrona → **Dostępność** oraz **Automatyzacja** dla Spotify i Muzyki.

### 6. Połączenie kablem nie działa

1. Włącz w telefonie **Debugowanie USB** (Opcje programisty) i po podłączeniu potwierdź „Zezwolić na debugowanie USB”.
2. Komputer potrzebuje `adb` (Android platform-tools); umieść `adb.exe` z jego dwiema bibliotekami w folderze, w którym zainstalowano StreamPhone.
3. Spróbuj innego kabla lub portu: niektóre kable tylko ładują.
4. Wi-Fi nie potrzebuje nic z tego i jest zalecaną drogą.

### 7. Widżet odtwarzacza nic nie pokazuje

1. Windows: odtwarzacz musi zgłaszać się do sterowania multimediami Windows (Spotify, przeglądarki i większość odtwarzaczy to robi).
2. Mac: obsługiwane są tylko Spotify i Muzyka.
3. Najpierw coś włącz; widżet pokazuje tylko to, co gra lub jest wstrzymane.

### 8. Ekran telefonu gaśnie

1. Aplikacja na Androida sama utrzymuje włączony ekran.
2. W przeglądarce dotknij strony raz po załadowaniu; jeśli nadal gaśnie, włącz *Opcje programisty → Pozostaw włączony ekran* (Android) albo ustaw *Autoblokada → Nigdy* (iPhone).

### 9. Discord nikogo nie pokazuje albo nie moich znajomych

1. Discord nie udostępnia aplikacjom twojej listy znajomych; StreamPhone widzi tylko osoby na serwerach, na których jest twój własny bot, albo na serwerach z włączonym widżetem.
2. Stan bota „Brak intencji”: włącz w Developer Portalu *Presence Intent* i *Server Members Intent*.
3. Stan bota „Discord odrzucił token”: wklej nowy token (Reset Token).
4. Imiona znajomych wpisuj tak, jak pokazuje je Discord.

### 10. Aplikacja w telefonie sama się zamyka

1. Uruchom ją ponownie: wiersz na dole napisze, dlaczego się zamknęła. Dotknij go, aby skopiować szczegóły, i wklej je do zgłoszenia.

### 11. Aktualizacja się nie udaje

1. Pobierz instalator ze strony wydania i uruchom go sam.
2. Jeśli Windows zablokuje nową wersję (Smart App Control), używaj dalej tej, którą masz.

### 12. Zły język

1. W aplikacji na komputerze wybierz język u góry obok nazwy. **Jak urządzenie** używa języka każdego urządzenia.

## Zgłoszenie

Skopiuj, wypełnij i wyślij. Zrzuty ekranu bardzo pomagają.

```
Wersja StreamPhone na komputerze: (zakładka Połączenie → Aktualizacje → Zainstalowana wersja)
Wersja StreamPhone w telefonie: (Android: Ustawienia → Aplikacje → StreamPhone)
Komputer: (Windows 10/11 albo macOS i jego wersja)
Telefon: (model i wersja Androida, albo iPhone)
Połączenie: (Wi-Fi / kabel / przeglądarka)
Problem z listy powyżej: 
Co zrobiłeś(-aś): (krok po kroku)
Co się stało: (dokładne komunikaty błędów)
Czego się spodziewałeś(-aś): 
Szczegóły awarii z telefonu: (jeśli aplikacja sama się zamknęła)
```

## Gdzie to wysłać

Przez formularz na dole strony StreamPhone: https://opdev.pages.dev/p/streamphone. Wklej zgłoszenie do wiadomości (albo dołącz wypełniony arkusz) i dodaj zrzuty ekranu; zrzut można też wkleić prosto do wiadomości.

Albo załóż nowe zgłoszenie (issue) na GitHubie: https://github.com/opdev-271/StreamPhone/issues (dołącz zrzuty ekranu i wypełniony arkusz).
