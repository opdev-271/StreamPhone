# Changelog

Versions follow [semantic versioning](https://semver.org/). Each version has a `vX.Y.Z` tag on GitHub; releases come with the Windows installer and the Android app.

## 1.6.0 (beta) – 2026-12-27

- **Animated icons.** Every icon on a button has a short motion that suits it, like a set of animated UI icons: a refresh arrow turns, a bell rings, a heart beats, a download arrow drops, a paper plane flies off and comes back, a lock rattles, a Wi-Fi sign pulses, and anything else traces its own lines again. They move when the button is pressed, or by themselves one after another. **Animated icons** in the editor (on the Effects and Buttons tabs) turns them on or off, with a row of samples to try; in the config it is `"icons": { "animate": false }` or `"icons": { "mode": "loop" }`. The editor's own navigation and its icon picker move too when the mouse comes over them.
- **Retro displays.** Seven new themes with key packs of the same names, after the one-colour screens of old pocket devices: *LCD* (the grey-green glass of a pocket organiser), *LCD negative* (the same glass, dark), *Pocket console* (four shades of olive), *Backlit LCD* and *Amber* (a lit display), *Plasma* (orange on black) and *1-bit* (black on white). Every panel has a heavy outline with a thin line inside it, every other key is the same two colours the other way round like a pressed segment, and the second tone is made of dots. New in Effects: the scene **Pixel dither**, the screen effect **Display pixels (LCD)** and **Double outline (LCD)** for cards; for keys the ornament **Pixel dither** and the frame **Double outline (LCD)**.
- **Pick an app from a list.** A key that opens a program no longer needs its path typed in: **Open an app…** on the Buttons tab lists the apps installed on the computer (everything in the Start menu: desktop programs, apps from the Store, games added by launchers), with a search. Picking one sets what the key opens and fills in its label and, where there is one, its logo. Typing a target yourself (a website, a file, a command with arguments) stays under *A website, a file or a command of your own*. On a Mac the list is the apps in the Applications folders.
- **Fixed: Allow on the phone could hide the end of a long command.** The phone now always shows all of it, with the buttons after it, and for tools other than commands and files everything they were given. Commands over 4000 characters are asked about on the computer only.
- Fixed: a mistake in `config.json` was reported as a port in use. The window now says what is wrong and where.
- **A log file** for the Windows app, `streamphone.log` next to the config, for problem reports.
- Fixed: a phone that left the Wi-Fi counted as connected for minutes, and a permission question could wait for it. Both sides now notice within about 20 seconds.
- **The Android app follows the computer to a new address** after the router changes it, with no new pairing.
- **The Android app updates itself:** **Update** downloads the new version, checks it and installs it, without going through the browser.
- Updates: a slow download is no longer cut off after 20 seconds, and an installer without a digest from GitHub is not started.
- Fixed: the editor overwrote changes made to `config.json` by hand or in another window. It now takes them over.
- Everything from 1.5.1: the cyberpunk and anime themes, effects and the new look of the computer app.

- **macOS app**, being tried out: `scripts/build-mac.sh` builds StreamPhone.app and a .dmg on a Mac (Apple silicon, Intel or universal). The app lives in the menu bar, a click on the Dock icon brings the window back, and macOS is told why StreamPhone needs the local network. The README has a Mac section on building, installing an unsigned app and the permissions macOS asks for.
- **After the first test on a real Mac** (MacBook Air M1, macOS 26; 25 of 29 points worked): the media player and the play, next and previous buttons now follow whatever is playing, a video in a browser included, instead of Spotify and Music only. They ask the system's own Now Playing, which on macOS 15.4 and newer answers Apple's programs only, through `osascript`; on an older macOS Spotify and Music are asked themselves, as before. Not yet tried on a Mac. The README no longer promises the question about the local network: macOS does not always ask, and the phone connected without it.

## 1.5.1 – 2026-12-01

- **Cyberpunk and anime themes.** Eight new themes with key packs of the same names: *Cyberpunk* (a red console on black with cut corners, scan lines and tall katakana), *HUD* (white on black like a technical poster), *CRT* (a green tube screen), *Mecha* (a cockpit with warning stripes), *Sakura* (cherry blossom with falling petals), *Manga* (a comic page with ink outlines, screen tone and speed lines), *Twilight* (a town at dusk) and *City pop* (a striped sun over a grid).
- **Effects.** A new tab in the editor: a scene behind the widgets, an effect over the screen (scan lines, old screen, screen tone, grain), cut corners or corner brackets on cards, comic outlines, glowing text and console-style widget headings. Animation can be turned off for a slow phone.
- **Keys:** five new ornaments (petals, screen tone, speed lines, warning band, circuits), two frames (comic outline, corner brackets) and two shapes (pill, cut corners). **Match the buttons to the theme** dresses every panel of buttons in the theme's pack with one click.
- **The computer app looks different:** navigation with icons on the left (it shrinks to icons in a narrow window), the pages as tabs above the phone, a theme gallery sorted into groups where every tile is the theme in small, switches and filled sliders, widgets added from tiles. The window is dark from the first frame and the editor asks for the settings once instead of twice.
- Fixed: picking another theme after touching the wallpaper settings kept the previous theme's gradient, so the new theme never showed its own background. A page with its own theme no longer inherits the flat or the lifted card look of the theme around it.

## 1.5.0 – 2026-11-30

The first stable release since 1.2.1; it includes everything from the 1.4 betas.

- **Key packs.** 18 ready-made styles for a deck with their own palettes: cozy pastel ones (cotton candy, lavender, sage, ocean, peach, mint, sunset, night sky, candy, coffee) that alternate a light and a dark key, and arcade, neon, cyber, terminal, retro, black-and-white, paper and gold. Picked in the editor with a preview.
- **Ornaments, frames and shapes for keys:** clouds, waves, hills, sparkles, bubbles, stars, hearts, grid, scan lines, stripes, dots; a glossy rim, outline, neon glow, pressed-in or double frame; rounded, rounder, round or square keys; thin to bold icon lines and an icon size. Each key can override the deck.
- **About 300 icons and 70 app logos** (Discord, Twitch, YouTube, Spotify, Steam, OBS…) in groups, with a search in the editor.
- **More keys on a screen:** up to 12 columns, fixed rows, tight or loose spacing, square keys; ready key grids from 3 × 2 to 8 × 6 in the page gallery; pages can use a finer grid (18 × 9 or 24 × 12) for their widgets.
- **Updates.** The computer app and the Android app look for a newer version on GitHub at start (the computer also every 6 hours). On Windows the editor installs it with one click: the installer is downloaded from GitHub, checked against GitHub's digest and started. The phone offers the new APK. Stable users are offered stable versions, beta users betas too; the editor can switch checks off or betas on and off.
- **Known issue: Smart App Control.** The releases are not code-signed yet. On Windows 11 with Smart App Control on, Windows may block the installer, the app or an update, differently for each build. The README explains the options; signed releases are planned.
- Nine new themes to go with the packs: cotton, lavender, sage, peach, nightsky, candy, mono, coffee, luxe.

## 1.4.2 (beta) – 2026-11-30

- **Discord friends through your own bot.** Discord gives no app your friends list (only approved games may read it, and logging in with your own token breaks its terms), so the Discord widget can now use a bot of your own: create it once in Discord's Developer Portal, paste its token in the editor and invite it to the server your friends are on. The phone then shows who of them is online, what they play, which voice channel they sit in, and friends who are offline, greyed out. The editor walks through the setup and explains the limits; so does the README.
- The bot's token stays on the PC (`discord-bot.json`), never in the config and never on the phone. The bot has no permissions; it only watches who is online.
- Friends are matched by user name, display name or server nickname. A person on two servers is listed once.

## 1.4.1 (beta) – 2026-11-29

- **Computer on a network cable, phone on Wi-Fi.** The agent now listens on every private address of the computer (one per adapter: cable, Wi-Fi) instead of only the one it reaches the internet through, and still works when the computer has no internet at all. With several addresses, the Connection tab lets you choose which one the QR code leads to.
- **The phone finds the computer by itself.** The Android app lists the StreamPhone computers it sees on the network; tap one and confirm the question that pops up on the computer. No QR code, no typing. In a browser (iPhone), the unpaired screen has a button that asks the computer the same way. One question at a time, and an address that was turned down has to wait a minute.
- **Install and go.** A fresh install has Wi-Fi switched on, and the installer adds the firewall rule itself (Windows asks for administrator rights once; the uninstaller removes it). Existing installs keep their setting.
- **Android 17:** the app asks for access to devices on the local network. Without it, Android 17 lets the app reach nothing over Wi-Fi, not even a paired computer.
- **Windows firewall.** The Connection tab shows when no firewall rule lets phones in and adds one on request (Windows asks for administrator rights). The rule admits private addresses only, to the dashboard's port only, on every kind of network: a cabled computer is often on a network Windows calls public, where the rule Windows offers by itself does not apply.

## 1.4.0 (beta) – 2026-11-27

- **Ready-made pages.** The + next to the pages in the editor opens a gallery: video editing for Premiere Pro and DaVinci Resolve, After Effects, streaming, coding, Teams meetings, music, gaming and a computer overview, or an empty page. An added page is an ordinary page: every key and widget on it can be changed.
- **Wi-Fi is the recommended connection.** The Connection tab, the Android app and the README lead with it; the cable stays for places without Wi-Fi.
- **Security looks:** three new themes, `cyber`, `redteam` and `blueteam`, with square panels, a monospaced face and a grid or scan lines behind them.
- **iPhone in the browser:** the dashboard works as a home-screen app in Safari (not yet tried on a real iPhone). An app for iPhone is planned.
- **Pairing by typing the code:** the unpaired screen takes the code shown under the QR code, for where the QR link cannot reach, such as an iPhone's home-screen app.
- Key combinations may contain punctuation (`ctrl+=`, `shift+/`, `ctrl+shift+[`) and the number pad (`num0`–`num9`), which the editing shortcuts need.
- New icons for keys: undo, redo, save, flag, magnet, zoom-in, zoom-out, upload, copy, layers, film, hand.

## 1.2.1 – 2026-11-27

- **The pairing QR code opens the app.** Read by the phone's own camera, the link used to end in the browser. Older Androids now offer StreamPhone for it; on newer ones the page in the browser shows "Open in the app" and keeps the one-time code unused until you choose. The app asks before it connects to a computer from such a link.
- **Android app, scanner crash fixed:** "Scan QR code" closed the app, because a library the scanner needs for the camera permission (AndroidX Core) was missing from the package.
- Android app: a page process killed by the system no longer closes the app, and if the app does close by itself, the next start shows why (a tap copies the details).

## 1.2.0 – 2026-11-26

- **Windows app** with an installer: a window with the editor, an icon in the notification area, start with the system.
- **Android app**: full screen, display always on, finds the computer over the cable or Wi-Fi by itself, pairing by QR code or by typing the address, page turning with the volume keys.
- **Languages**: English, Czech, Slovak, German, Polish, Spanish and French, in the dashboard, the editor, the Android app, the tray menu and the installer. Each device follows its own language unless one is chosen in the editor. A fresh install names its pages and buttons in the system's language.
- When the Android app is installed, the agent opens it instead of the browser once the cable is plugged in.
- The agent is now also a library, used by the Windows app.
- Hardening: the agent refuses to start without its editor port (the app window can never show another program's page), the app and the preview address the agent by number instead of `localhost`, at most eight unpaired connections are checked at a time, the Android WebView may not read files of the phone, and the Android release build is not debuggable.
- The waiting screen's clock no longer overflows on phones set to a 12-hour format.

## 1.1.0 – 2026-11-26

- **Wi-Fi**: the phone connects without a cable. It is paired with a QR code from the editor (Connection tab); paired phones can be removed.
- **macOS**: the agent can launch apps, press key combinations, control Spotify and Music, the volume, lock the screen and turn the display off. Not yet verified on a real Mac.
- The phone's display stays on over Wi-Fi too, where a browser does not allow it the usual way.
- The HTTPS client used for Discord can be left out of a build (`--no-default-features`).

## 1.0.1 – 2026-11-26

- The project is licensed under MIT.

## 1.0.0 – 2026-11-26

First release.

- An agent for Windows (Rust); the phone connects over USB with nothing to install on it.
- Buttons: launching programs, key combinations, music, volume, locking the PC; four looks, custom icons, text keys.
- Widgets: clock, media player, system load, processes, calendar, focus timer, to-do list.
- AI tools: sessions of Claude Code and Codex, answering a permission request from the phone, local models (LM Studio, Ollama, OpenAI-compatible servers).
- Discord: who is online on a server, through the public server widget.
- Look: ten themes, wallpapers, see-through cards, custom font, night mode.
- An editor in the PC's browser: drag-and-drop layout with a live preview.
