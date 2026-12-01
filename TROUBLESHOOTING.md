# StreamPhone: when something does not work

**English** · [Čeština](TROUBLESHOOTING.cs.md) · [Slovenčina](TROUBLESHOOTING.sk.md) · [Deutsch](TROUBLESHOOTING.de.md) · [Polski](TROUBLESHOOTING.pl.md) · [Español](TROUBLESHOOTING.es.md) · [Français](TROUBLESHOOTING.fr.md)

Find your problem below and try the steps one by one; most problems are solved by the first two. If nothing helps, fill in the report at the end (or the sheet in `StreamPhone-problem-report.xlsx`) and send it.

## First, quickly check

- [ ] StreamPhone runs on the computer (its icon is in the notification area or the menu bar).
- [ ] The phone and the computer are connected to the same router, and the phone is not on a guest Wi-Fi.
- [ ] In the computer app, tab **Connection**, **Allow Wi-Fi** is on.
- [ ] You have the latest version on the computer and on the phone ([releases](https://github.com/opdev-271/StreamPhone/releases)).
- [ ] Closing and starting StreamPhone again on both devices did not help.

## Common problems

### 1. The phone does not find the computer

1. Check the quick list above, especially the guest Wi-Fi: guest networks keep devices apart on purpose.
2. In the tab **Connection**, if it says the Windows firewall may be blocking the phone, click **Allow in the firewall** and confirm.
3. If the computer is on several networks (cable and Wi-Fi, VPN, virtual machines), pick another address under **Computer's network**; it should start the same way as the phone's address.
4. Android 17 and newer: the app must be allowed to find nearby devices (Settings → Apps → StreamPhone → Permissions).
5. Mac: allow StreamPhone to find devices on local networks (System Settings → Privacy & Security → Local Network).
6. Still nothing? In the phone app tap **Enter address** and type the address and code from the tab **Connection**.

### 2. Windows will not install or start StreamPhone

1. "Windows protected your PC": click **More info** → **Run anyway**.
2. "Smart App Control blocked an app": StreamPhone is not code-signed yet. See *Smart App Control* in the README: wait for a signed release, try an older version, or (carefully) turn Smart App Control off.
3. An antivirus may also stop it; allow StreamPhone there.

### 3. The pairing code does not work

1. A code works once and for 10 minutes. Click **New code** in the tab **Connection** and use the new one.
2. After eight wrong tries the code is replaced; use the new one shown on the computer.
3. Type it exactly as shown; letters are not case-sensitive.

### 4. No question appears on the computer when the phone asks to connect

1. It may be behind other windows; look on the taskbar or in the Dock.
2. Only one question is shown at a time. After **No**, the same phone has to wait a minute before asking again.
3. On a Mac the question closes by itself after 90 seconds as a no.

### 5. The phone connects but the buttons do nothing

1. A button that starts a program needs the right path for your computer; edit it in the tab **Buttons**.
2. Key combinations go to the window in front; click into the program first.
3. Some programs running as administrator ignore keys sent by a normal program.
4. Mac: allow StreamPhone in System Settings → Privacy & Security → **Accessibility**, and **Automation** for Spotify and Music.

### 6. The cable connection does not work

1. Turn on **USB debugging** on the phone (Developer options) and confirm "Allow USB debugging" after plugging in.
2. The computer needs `adb` (Android platform-tools); put `adb.exe` and its two libraries into the folder StreamPhone is installed in.
3. Try another cable or port: some cables only charge.
4. Wi-Fi needs none of this and is the recommended way.

### 7. The player widget shows nothing

1. Windows: the player must report to Windows' media controls (Spotify, browsers, most players do).
2. Mac: only Spotify and Music are supported.
3. Start playing something first; the widget shows only what is playing or paused.

### 8. The phone screen turns off

1. The Android app keeps the screen on by itself.
2. In a browser, touch the page once after it loads; if it still turns off, turn on *Developer options → Stay awake* (Android) or set *Auto-Lock → Never* (iPhone).

### 9. Discord shows nobody or not my friends

1. Discord does not give apps your friends list; StreamPhone sees only people on servers your own bot is on, or servers with the widget switched on.
2. Bot status "Intents missing": switch on *Presence Intent* and *Server Members Intent* in the Developer Portal.
3. Bot status "Discord turned the token down": paste a new token (Reset Token).
4. Type friends' names as Discord shows them.

### 10. The app on the phone closes by itself

1. Start it again: a line at the bottom says why it closed. Tap it to copy the details and paste them into the report.

### 11. The update fails

1. Download the installer from the release page and run it yourself.
2. If Windows blocks the new version (Smart App Control), keep using the one you have.

### 12. Wrong language

1. In the computer app choose the language next to the name at the top. **Follow the device** uses the language of each device.

## Report

Copy this, fill it in and send it. Screenshots help a lot.

```
StreamPhone version on the computer: (tab Connection → Updates → Installed version)
StreamPhone version on the phone: (Android: Settings → Apps → StreamPhone)
Computer: (Windows 10/11 or macOS, and its version)
Phone: (model and Android version, or iPhone)
Connection: (Wi-Fi / cable / browser)
Problem from the list above: 
What you did: (step by step)
What happened: (exact error messages)
What you expected: 
Crash details from the phone: (if the app closed by itself)
```

## Where to send it

Through the form at the bottom of the StreamPhone page: https://opdev.pages.dev/p/streamphone. Paste the report into the message (or attach the filled-in sheet) and add the screenshots; a screenshot can also be pasted straight into the message.

Or open a new issue on GitHub: https://github.com/opdev-271/StreamPhone/issues (attach the screenshots and the filled-in sheet).
