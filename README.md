# StreamPhone

**English** · [Česky](README.cs.md)

An old Android phone as a touch panel for your computer. It connects with a USB cable or over Wi-Fi. A desktop app with an editor runs on the computer; the phone runs the StreamPhone app, or just a browser.

> **Windows 11 with Smart App Control on may refuse to run StreamPhone.** The program is not code-signed yet, and Smart App Control decides about every unsigned file on its own: on the same computer one version ran and the next one was blocked. If Windows says *"Smart App Control blocked an app that may be unsafe"*, see [Smart App Control](#smart-app-control) for what you can do. Signed releases are planned. Windows 10, and Windows 11 with Smart App Control off (the usual case), are not affected.

![The home page in the night sky look](docs/150-home-en.png)

What it does:

- **Buttons** like a stream deck: open programs (picked from the list of apps installed on the computer), press key combinations, control music and volume, lock the PC. 33 ready-made key packs from pastel to neon, cyberpunk, manga and old one-colour displays, ornaments, frames and shapes, about 300 icons and 70 app logos, your own icons, text keys, up to 12 columns.
- **Overview**: clock, media player with album art, system load, processes you can end, calendar.
- **Work**: focus timer and to-do list.
- **AI tools**: sessions of Claude Code, Codex and others, answering a permission request from the phone, local models in LM Studio and Ollama.
- **Discord**: which of your friends are online, what they play and which voice channel they are in, through a bot of your own or a server's widget.
- **Look**: 37 themes (cyberpunk, anime, retro displays, cozy…) with scenes and screen effects, animated icons, wallpapers, see-through cards, your own font, night mode.
- **Editor** on the PC: drag-and-drop layout with a live preview of the phone, and a gallery of ready-made pages.
- **Updates**: both apps look for a new version on GitHub; on Windows the editor installs it with one click.
- **Languages**: English, Czech, Slovak, German, Polish, Spanish and French.

| | |
|---|---|
| ![A page of keys with the cotton candy pack and app logos](docs/150-pastel-en.png) | ![The same keys with the neon pack](docs/150-neon-en.png) |
| A page of keys with the cotton candy pack and app logos | The same keys with the neon pack |
| ![A ready-made page: streaming](docs/150-stream-en.png) | ![The editor on the PC: picking a key pack, with a live preview of the phone](docs/150-keys-editor-en.png) |
| A ready-made page: streaming | The editor on the PC: picking a key pack, with a live preview of the phone |

![A Claude Code session asking for permission](docs/150-ai-en.png)

| Computer | Phone | Cable | Wi-Fi |
|---|---|---|---|
| Windows 10 64-bit or newer | Android 8 or newer | yes | yes |
| Windows | iPhone (in Safari; an app comes later) | no | yes |
| macOS 11 or newer (being tried, see [macOS](#macos)) | Android 8 or newer, iPhone in Safari | yes | yes |

Linux is not supported for now.

Status: an early version. Developed and tried on Windows 11 with an Android emulator; not yet verified on a real phone running Android 8. The Claude Code, Codex, LM Studio, Ollama and Discord integrations are verified against simulated data.

## Install

You need two files from the [releases](https://github.com/opdev-271/StreamPhone/releases): `StreamPhone_x.y.z_x64-setup.exe` for the computer and `StreamPhone-x.y.z.apk` for the phone. Open a release's **Assets** to see them. The steps below are for version 1.4.1 and newer.

### 1. The computer (Windows 10 or 11)

1. Download `StreamPhone_x.y.z_x64-setup.exe` and run it.
2. **If Windows shows "Windows protected your PC"** (SmartScreen): click **More info**, then **Run anyway**. This appears because the installer is not code-signed yet.
3. **If Windows says the app was blocked by Smart App Control**, see [Smart App Control](#smart-app-control) below. There is no "run anyway" for that one.
4. Go through the installer. Near the end Windows asks **"Do you want to allow this app to make changes to your device?"** for *Network Command Shell*: say **Yes**. That is the installer adding the firewall rule that lets your phone in. If you say No, nothing breaks; you can add the rule later (step 3 of the troubleshooting list).
5. StreamPhone opens a window with the editor and puts an icon into the notification area (next to the clock). Closing the window does not quit it.
6. Open the **Connection** tab and check that **Allow Wi-Fi** is on. A fresh install has it on; an install updated from an older version keeps what it had.

### 2. The phone (Android 8 or newer)

1. On the phone, download `StreamPhone-x.y.z.apk` and open it.
2. Android asks to allow installing from this source (your browser or file manager): allow it, then tap **Install**. If Play Protect warns about an unknown app, choose **Install anyway**.
3. Open StreamPhone. **On Android 17 and newer** it asks to find and connect to nearby devices: tap **Allow**. Without it Android lets the app reach nothing on Wi-Fi.

### 3. Connect them

The phone and the computer have to be connected to the same router. The computer may be on a network cable and the phone on Wi-Fi.

1. In the app on the phone, the computer shows up by itself as a green button with its name. Tap it.
2. On the computer a question pops up: *"The phone … wants to connect to this computer. Allow it?"* Click **Yes**.
3. The dashboard appears on the phone. From now on the phone connects by itself whenever both are on.

Other ways to pair, if you prefer: **Scan QR code** in the phone app and point it at the code in the Connection tab, or type the eight-character code shown under the QR code.

**iPhone** (no app yet): scan the QR code in the Connection tab with the camera; the dashboard opens in Safari. Or open the address shown there and tap **Ask the computer to allow it**.

### If the phone does not find the computer

1. **Same network?** Both on the same router, and the phone not on a guest Wi-Fi: guest networks keep devices apart on purpose.
2. **Is Wi-Fi allowed?** Connection tab → **Allow Wi-Fi** must be on.
3. **Firewall.** If the Connection tab says *"The Windows firewall may be blocking the phone"*, click **Allow in the firewall** and say Yes to Windows. This is the usual cause with a computer on a network cable, because Windows often treats that network as public.
4. **Several networks on the computer** (cable and Wi-Fi, a VPN, virtual machines): pick another address under **Computer's network** in the Connection tab; it should start the same way as the phone's address.
5. **Still nothing?** In the phone app tap **Enter address** and type the address and code from the Connection tab. If that works, only the automatic search is being blocked by the network.
6. **Without Wi-Fi:** a USB cable works too. Turn on USB debugging on the phone and plug it in; the computer needs `adb` from the [Android platform-tools](https://developer.android.com/tools/releases/platform-tools) (`adb.exe` and its two libraries in the folder StreamPhone was installed to).

### Smart App Control

Smart App Control is a Windows 11 feature that only lets through apps that are signed by a known publisher or that Microsoft's service considers well known. StreamPhone is not signed yet, so on a computer where it is **On**, Windows may refuse to run the installer or the app: *"Smart App Control blocked an app that may be unsafe"*. Unlike SmartScreen, it offers no way to allow a single app.

- **Check it:** Windows Security → App & browser control → Smart App Control settings. It says On, Evaluation or Off. Only "On" blocks; many computers have it Off, and Windows 10 does not have it at all.
- **If it blocks StreamPhone**, there are three ways, from the safest:
  1. **Wait for a signed release.** Code signing is planned; then Smart App Control lets StreamPhone through.
  2. **Try an older version** from the [releases](https://github.com/opdev-271/StreamPhone/releases). Smart App Control judges every file separately, so an older version may run where a newer one does not (the phone app works with it the same way).
  3. **Turn Smart App Control off** on the page above. Think before you do: it protects the whole computer, and on most versions of Windows it cannot be turned back on without resetting or reinstalling Windows.
- **It can hit the update too.** Even when one version runs, the next one may be blocked. If **Update** in the editor fails, or Windows blocks the new installer, keep using the version you have and see the release page.
- **What we know:** on the one computer where this was tried with Smart App Control on, 1.4.1 and 1.4.2 ran. Of the 1.5.0 builds, one had its command-line agent blocked and its installer let through; the next build of the same version had it the other way round, the app and the installer blocked. So nobody can promise that a given unsigned version runs until the releases are code-signed.
- **Building from source** on such a computer does not work: Smart App Control blocks the helper programs the Rust compiler creates. The releases are therefore built by GitHub Actions (`.github/workflows/build.yml`).

**More problems and their fixes**, and a report form to fill in when nothing helps: [TROUBLESHOOTING.md](TROUBLESHOOTING.md) (in all seven languages) and `StreamPhone-problem-report.xlsx`.

### The Windows app

![The Windows app](docs/windows-app-en.png)

- **The window** is the editor: layout, look, buttons, connection, all with a live preview of the phone.
- **Closing the window** does not quit the app; the phone keeps working. Quit from the icon in the notification area.
- **Start with the system** is switched on in the same icon's menu.
- The install also contains `streamphone-agent.exe` for the command line (hooks of AI tools, running without a window).

### The Android app

![The Android app](docs/android-app-en.png)

- **Full screen**, no browser bars, and the display stays on.
- **Finds the computer by itself**: first over the cable, then at the Wi-Fi address it is paired with.
- **Pairing**: scan the QR code from the editor (Connection tab), or type the address and the code.
- **Volume keys** turn the pages.
- **Back** opens the connection screen (another computer, forgetting the Wi-Fi).
- When the app is installed, the agent opens it instead of the browser once the cable is plugged in.

## Languages

The dashboard, the editor, the Android app, the tray menu and the installer speak English, Czech, Slovak, German, Polish, Spanish and French.

- **By default** each device uses its own language (the phone its system language, the editor the browser's), otherwise English.
- **One language for everything**: pick it in the editor next to the title, or set `"language": "de"` in the config (`"auto"` restores the default).
- **A fresh install** names the default pages and buttons in the system's language. Names you type yourself are not translated.
- The Android app follows the phone's language (its connection screen); the dashboard inside follows the setting above.

Translations live in `ui/src/lib/strings.ts`, `ui/src/editor/strings.ts`, `crates/agent/src/lang.rs` and `android/app/src/main/res/values-*`. The texts in the code are Czech and double as lookup keys; a missing translation falls back to English.

## How it works

- `crates/agent` – the agent on the PC (Rust). Serves the UI, sends data over a WebSocket and carries out actions. Listens on `127.0.0.1` only.
- `crates/app` – the Windows app (Tauri): the agent in a window, a tray icon, an installer.
- `android` – the Android app (Java, WebView).
- `ui` – the phone's interface and the editor (Svelte 5 + TypeScript). Embedded into the agent at build time.
- Cable: the agent finds `adb` itself and, when a phone is plugged in, forwards its port to it (`adb reverse`) and opens the dashboard there.
- Wi-Fi: the agent offers the dashboard at the computer's address on the local network, to paired phones only.

## Running from source

You need Node.js, Rust and the Android platform-tools (`adb`).

```powershell
cd ui; npm install; npm run build; cd ..
cargo run -p streamphone-agent
```

The dashboard is then at `http://localhost:47800/` (on the PC and on a phone connected by cable) and the editor at `http://localhost:47801/` (PC only).

On the phone, turn on **Developer options → USB debugging** and confirm the "Allow USB debugging" prompt after plugging in. In Chrome, **Add to Home screen** then gives you a full-screen app.

## Connecting over Wi-Fi

**Android:** scan the QR code in the StreamPhone app. **iPhone:** scan it with the camera; the dashboard opens in Safari. *Share → Add to Home Screen* then gives a full-screen app; iOS keeps its storage apart from Safari's, so it pairs separately: type the code shown under the QR code. Any phone can pair that way. An iPhone on plain http cannot be kept awake by the page, so set *Settings → Display & Brightness → Auto-Lock → Never* while it serves as a panel. **The iPhone path has not been tried on a real iPhone yet.**

A fresh install has Wi-Fi switched on and the installer adds the firewall rule (Windows asks for administrator rights once), so there is nothing to set up: open the app on the phone, tap the computer's name and confirm the question on the computer. Nobody gets in without that confirmation, a pairing code, or an earlier pairing. Installs from before 1.4.1 keep their setting; Wi-Fi is switched in the editor's **Connection** tab (or `"wireless"` in the config). To pair with the QR code instead:

1. Turn on **Allow Wi-Fi**. The editor shows a QR code.
2. Scan it with a phone on the same network. The dashboard opens and the phone is paired.
3. Use the browser's **Add to Home screen** to make it a full-screen app (or use the Android app).

How it is secured:

- **Pairing**: the QR code carries a one-time code (valid for 10 minutes, thrown away after eight wrong guesses). The phone trades it for a secret of its own, which is not sent over the network again: on every connection the phone only signs a random challenge with it.
- **Nothing without pairing**: an unpaired device on the network gets neither the settings nor the data, and cannot press buttons.
- **Revoking**: a phone can be removed in the Connection tab and is disconnected within seconds. Switching Wi-Fi off works just as fast.
- **Local network only**: the agent listens on the computer's private address (192.168.x.x, 10.x.x.x, 172.16–31.x.x), never on a public one. The editor and the endpoint for AI tools stay reachable from the computer itself only.
- **What a phone may not do**: as over the cable, it can only press buttons. What a button launches can be changed from the PC alone.
- **The connection is not encrypted.** It keeps out other devices on a home network, not somebody who can listen to or tamper with the network's traffic. Use it on a network you trust, not on public Wi-Fi. Wallpaper pictures and album covers are reachable without pairing.

The first time, Windows asks whether to allow StreamPhone on the network: allow it for **private** networks. Paired phones are kept in `devices.json` next to the config.

When the router gives the computer another address, the Android app finds it again by itself, within about a minute: the computer proves that it knows the pairing. A browser (iPhone) keeps the pairing per address and has to be paired again; reserving a fixed address for the computer in the router avoids that.

**The log** of the Windows app is `streamphone.log` next to the config (the previous part is `streamphone.old.log`). Add it to a problem report. It holds no key contents, to-do texts or tokens, but it does name paired phones, their local addresses and paths on your computer.

Over Wi-Fi a browser does not let a page keep the display on the usual way. The dashboard works around it by playing a tiny silent video, started by the first touch. If the display still turns off, enable `Developer options → Stay awake` on the phone (the Android app does not need any of this).

## Updates

Both apps look for a newer StreamPhone on GitHub by themselves; nothing about the computer or the phone is sent, it is one request to GitHub's public list of releases.

- **Computer:** at start and every 6 hours. When there is a new version, the editor shows it at the top with **Update**: the installer is downloaded from GitHub, checked against the digest GitHub publishes for it (without one it is not started), and started; StreamPhone closes and the installer replaces it, settings included. **Release page** opens the release in the browser instead. The **Connection** tab has the switch for automatic checks, a **Check now** button and the choice of beta versions.
- **Phone (Android app):** at start, at most once an hour. A new version shows a dialog with **Update**, **Later** and **Skip this version**. Update downloads the APK from GitHub, checks it against GitHub's digest and installs it over the old one; the pairing stays. The first time, Android asks you to allow StreamPhone to install apps, and it may ask you to confirm the update. The app closes afterwards; open it again. (Versions before 1.6.0 open the download in the browser instead.)
- **Which versions:** whoever is on a stable version is offered stable versions only; whoever is already on a beta is offered betas too. On the computer this can be set to always or never.
- The update itself is installed by Windows like any download, so Smart App Control applies to it the same way (see [Smart App Control](#smart-app-control)).

## macOS

> **Being tried out.** The Mac app is built on a Mac with one script and has not been released yet. Its macOS parts have not run on a real Mac before; please report what does not work.

### Build it

On a Mac with macOS 11 or newer:

1. Install the **Xcode Command Line Tools** (`xcode-select --install` in Terminal), **Rust** from <https://rustup.rs> and **Node.js** 20 or newer from <https://nodejs.org>.
2. Get the source (this repository; on the `v1.6` branch while the Mac app is being tried) and open Terminal in its folder.
3. Run `bash scripts/build-mac.sh`. It builds the interface, the agent and the app, and puts `StreamPhone_x.y.z_aarch64.dmg` (Apple silicon) or `…_x64.dmg` (Intel) into the folder `vydani`. `bash scripts/build-mac.sh universal` makes one app for both processors.

### Install and start it

1. Open the `.dmg` and drag **StreamPhone** onto **Applications**.
2. Start it from Applications. A StreamPhone built on your own Mac opens straight away. One **downloaded** from the internet is not signed by an identified developer yet, so macOS refuses it the first time: open **System Settings → Privacy & Security**, scroll down to the message about StreamPhone and click **Open Anyway**. If macOS instead says the app "is damaged", run `xattr -dr com.apple.quarantine /Applications/StreamPhone.app` in Terminal once.
3. The window with the editor opens and an icon appears in the menu bar. Closing the window keeps StreamPhone running; a click on its Dock icon brings it back, **Quit** is in the menu-bar icon's menu.
4. **Allow** what macOS asks for:
   - *"Allow StreamPhone to find devices on local networks?"* (macOS 15 and newer): yes. macOS does not always ask; if the phone finds the Mac and connects, nothing more is needed. If it does not, look under `System Settings → Privacy & Security → Local Network` and switch StreamPhone on.
   - *"Accept incoming network connections?"* (only with the macOS firewall on): **Allow**.
   - **Automation** for Spotify and Music, if macOS asks the first time a button controls them (on macOS 15.4 and newer it usually does not need to).
   - **Accessibility** for key combinations and locking: `System Settings → Privacy & Security → Accessibility`, switch StreamPhone on.
5. Connect the phone as on Windows: the Android app finds the Mac by itself; tap it and click **Yes** in the question on the Mac (it closes by itself, as a no, after 90 seconds).

### What works how

| Feature | How it is done | Note |
|---|---|---|
| Launching | `open` | an app's name (`"Safari"`), a path or a link |
| Key combinations | AppleScript | `ctrl`, `shift`, `alt` (Option), `win` or `cmd` (Command) |
| Media player | the system's Now Playing, through `osascript` (macOS 15.4 and newer); otherwise AppleScript | whatever is playing, a video in a browser included; on an older macOS Spotify or Music only; no album art |
| Volume, mute | AppleScript | outputs without software volume (HDMI) cannot be set |
| Lock | the Ctrl-Cmd-Q shortcut | |
| Display off | `pmset displaysleepnow` | |
| A phone asking to connect | a dialog on the Mac | |
| Firewall, one-click update | not on the Mac | the editor links to the release page instead |
| System load, processes, timer, to-do, AI, Discord, Wi-Fi | shared code | |

The config is at `~/Library/Application Support/StreamPhone/config.json`. The paths in the default buttons are for Windows; change them in the editor. For the cable connection `adb` is looked for in `~/Library/Android/sdk/platform-tools` and on the `PATH` (e.g. `brew install android-platform-tools`).

## Configuration

Pages, widgets and buttons live in `%APPDATA%\StreamPhone\config.json` (created on first start from `crates/agent/default-config.json`). Saved changes show up on the phone by themselves within a second. A file with a mistake is ignored and the previous config stays in effect (the error is written to the log). When the file has a mistake at start-up, StreamPhone says where. An open editor takes over changes made to the file by itself. Only a changed `port` needs a restart.

A page is a 12 × 6 grid; a widget has a position `x`, `y` and a size `w`, `h`. Widget types: `clock`, `media`, `system`, `deck`, `timer`, `todo`, `processes`, `calendar`, `ai`, `models`, `discord`.

Button actions (`action.do`):

| Action | Parameters |
|---|---|
| `launch` | `target` (a program, file, URL or a link such as `spotify:`), optionally `args`. In the editor an installed app is picked from a list, which writes `shell:AppsFolder\…` here: the app's entry in the Start menu, apps from the Store included. |
| `keys` | `combo`, e.g. `ctrl+shift+esc` |
| `media.play_pause`, `media.next`, `media.prev` | – |
| `audio.mute_toggle`, `audio.set_volume` | `level` 0–1 |
| `system.lock`, `display.off` | – |
| `timer.toggle` | starts / pauses the timer; optionally `focus` and `rest` in minutes |
| `timer.reset`, `timer.skip` | – |

`launch` and `keys` can only come from the config on the PC. The phone sends the number of a button, never a command.

## Work widgets

| Widget | What it does | `config` |
|---|---|---|
| `timer` | Focus timer: after a block of work it starts the break by itself; after the break it waits. The phone buzzes at the end of each phase. | `focus` (minutes, default 25), `rest` (default 5) |
| `todo` | To-do list. You add and tick tasks on the phone; they are stored in `todos.json` next to the config. | `title` |
| `processes` | The programs using the most CPU or memory. End one with two taps (the row, then "End"). | `sort` (`cpu` or `mem`), `kill` (`false` forbids ending) |
| `calendar` | A month calendar with today marked. No events yet. | `weekStart` (`monday` or `sunday`) |

The timer runs in the agent, so it survives the phone disconnecting; it starts over when the agent restarts. Only a program the agent currently lists can be ended, and never system processes or the agent itself.

## AI tools on the phone

The `ai` widget shows running sessions of Claude Code, Codex and other tools (each tagged with where it comes from): the project, the prompt, what it is doing and whether it works, waits for you or has finished. The phone buzzes when a session finishes or asks something. A tool permission request can be answered right on the phone with **Allow** and **Deny**.

Claude Code reports through hooks. Add this to `%USERPROFILE%\.claude\settings.json` (merge it with what is already there) and restart Claude Code. The editor prepares the same text when you select the AI sessions widget in the Layout tab.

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

How Allow / Deny works:

- A permission request waits for an answer from the phone, 45 seconds by default (`wait` on the widget, 5–300). Meanwhile the question does not appear in Claude Code's window. If no answer comes, Claude Code asks as usual.
- It only waits when the widget is on some page, has answering enabled and a phone is showing it right now. Otherwise Claude Code asks in its own window at once.
- `"approve": false` on the widget turns answering off; the phone then only watches. Leaving out the `PermissionRequest` hook does the same.
- Tapping Allow runs a command on your computer, which is why the phone shows the whole command or file in question, however long; the buttons come after it. A command of more than 4000 characters is not asked about on the phone but in Claude Code's own window.
- Events are received on the editor's port, which is never forwarded to the phone. A phone therefore cannot fake a session or a request; it can only answer one the agent itself has shown.
- When the agent is not running, the hooks fail quietly and Claude Code works on unchanged.

The widget does not show usage or subscription limits; Claude Code does not provide them through hooks.

### Codex

Codex has no HTTP hooks; it runs a program. The agent has a `hook` command for that, which takes the event from standard input and passes it to the running agent. Save as `%USERPROFILE%\.codex\hooks.json` (adjust the path to the agent; the editor prepares the exact text with your path):

```json
{
  "hooks": {
    "SessionStart":     [{ "hooks": [{ "type": "command", "command": "\"C:\\path\\streamphone-agent.exe\" hook --source codex", "timeout": 5 }] }],
    "UserPromptSubmit": [{ "hooks": [{ "type": "command", "command": "\"C:\\path\\streamphone-agent.exe\" hook --source codex", "timeout": 5 }] }],
    "PreToolUse":       [{ "hooks": [{ "type": "command", "command": "\"C:\\path\\streamphone-agent.exe\" hook --source codex", "timeout": 5 }] }],
    "PostToolUse":      [{ "hooks": [{ "type": "command", "command": "\"C:\\path\\streamphone-agent.exe\" hook --source codex", "timeout": 5 }] }],
    "Stop":             [{ "hooks": [{ "type": "command", "command": "\"C:\\path\\streamphone-agent.exe\" hook --source codex", "timeout": 5 }] }],
    "SessionEnd":       [{ "hooks": [{ "type": "command", "command": "\"C:\\path\\streamphone-agent.exe\" hook --source codex", "timeout": 5 }] }]
  }
}
```

A simpler variant that only reports a finished answer is one line in `%USERPROFILE%\.codex\config.toml`:

```toml
notify = ["C:\\path\\streamphone-agent.exe", "report", "--source", "codex"]
```

With Codex the phone only watches the sessions. Allow / Deny works for Claude Code only.

### Other tools

Anything else (Aider, Gemini CLI, Cursor, your own scripts) reports with the `report` command. You choose the name after `--source`; the phone shows it as a tag:

```powershell
streamphone-agent report --source aider --status working --title "Refactoring the cart"
```

```powershell
streamphone-agent report --source aider --status done --detail "Done, 3 files"
```

| Option | Meaning |
|---|---|
| `--status` | `working`, `waiting` (for you), `done`, `idle`, `end` (remove from the list) |
| `--title`, `--detail` | the prompt and the line under it |
| `--session` | tells several sessions of one tool apart; without it a tool has one |
| `--cwd` | the project folder; defaults to where the command runs |

A tool with hooks that sends the event as JSON on standard input connects through `streamphone-agent hook --source name`. The agent understands the event names of Claude Code and Codex and a few similar ones (`BeforeTool`, `AfterTool`, `beforeShellExecution`, `stop`…).

Both commands always exit successfully and stay silent when the agent is not running, so a tool calling them is never held up or broken. The same can be sent directly: `POST http://127.0.0.1:47801/api/event` with a JSON body `{ "source", "status", "title", "detail", "session", "cwd" }`.

### Local models

The `models` widget shows which local model servers are running and what they have in memory:

| Server | How it is asked | What you see |
|---|---|---|
| LM Studio (`lmstudio`) | `GET /api/v1/models`, older versions `/api/v0/models` | loaded models, quantization, size, number on disk |
| Ollama (`ollama`) | `GET /api/ps` and `/api/tags` | loaded models, quantization, size, number on disk |
| anything OpenAI-compatible (`openai`) | `GET /v1/models` | the models on offer |

Without any setting it watches LM Studio at `http://127.0.0.1:1234` and Ollama at `http://127.0.0.1:11434`. Add other servers (llama.cpp, Jan, KoboldCpp, LocalAI, vLLM, text-generation-webui) in the editor or by hand:

```json
{ "id": "ai-models", "type": "models", "x": 7, "y": 0, "w": 5, "h": 6,
  "config": { "hideOffline": false, "servers": [
    { "name": "LM Studio", "url": "http://127.0.0.1:1234", "kind": "lmstudio" },
    { "name": "llama.cpp", "url": "http://127.0.0.1:8080", "kind": "openai" } ] } }
```

`http://` addresses only, no authentication. If tokens are enabled in LM Studio, the widget sees it as stopped. Loading and unloading models from the phone is not possible yet.

## Discord

The `discord` widget shows who is online: status (online, idle, do not disturb), what they play and which voice channel they are in. Friends you list are sorted first and highlighted, and the phone buzzes when one comes online.

### Why it does not simply show your friends list

This is the part that does not work the way one would want. **Discord does not give your friends list to other apps.** Only games built on Discord's Social SDK may read it, and only after Discord approves them (the `relationships.read` permission). Logging in with your own account's token would get at it, but that is a "self-bot", forbidden by Discord's terms, and Discord can ban the account for it. StreamPhone does not do that.

What is left are the two ways Discord allows, and both see **servers**, not your friends list:

| | Your own bot (recommended) | Server widget |
|---|---|---|
| Who you see | everybody on the servers the bot is on | only those online right now, at most 100 |
| Offline friends | yes, greyed out | no |
| Setup | create a bot once (5 minutes), invite it to a server | a server admin turns the widget on |
| Friends on no shared server | not visible | not visible |

So a friend shows up only if they are on a server with your bot (or on a server with the widget on). The simple way: make a small private server for you and your friends and invite the bot there.

### Your own bot

1. In the Windows app select the Discord widget (Layout tab) and click **Open the Developer Portal**, or go to <https://discord.com/developers/applications>. Sign in with your Discord and click **New Application**; name it StreamPhone, for example.
2. On the left open **Bot**. Switch on **Presence Intent** and **Server Members Intent** and save the changes.
3. On the same page click **Reset Token**, copy the token and paste it into **Bot token** in the widget's settings, then **Save**. Never send the token to anyone: whoever has it controls the bot.
4. The status turns to *Connected*. Click **Invite the bot to a server** and pick the server your friends are on (you need the *Manage Server* right there; on your own server you have it).
5. Type your friends into **Names**: their user name, display name or server nickname.

The token stays on the PC in `%APPDATA%\StreamPhone\discord-bot.json` (plain text, like a password saved in a file), never in `config.json` and never on the phone. The bot has no permissions: it writes and deletes nothing, it only sees who is online. **Remove the bot** in the editor deletes the token from the PC; delete the application in the Developer Portal to get rid of the bot itself.

If the status says *Intents missing*, step 2 was skipped. *Discord turned the token down* means the token was reset or mistyped: paste a fresh one.

### Server widget (no bot)

1. A server admin turns on `Server Settings → Widget → Enable Server Widget`.
2. The **Server ID** is on the same page. Enter it under **Servers** in the widget.

```json
{ "id": "social-discord", "type": "discord", "x": 0, "y": 0, "w": 4, "h": 6,
  "config": { "servers": ["290926798626999250"], "friends": ["adam", "Zuzka"], "onlyFriends": false, "notify": true } }
```

| Option | Meaning |
|---|---|
| `servers` | up to five server IDs with the widget on (not needed for servers the bot is on) |
| `friends` | names as Discord shows them (case does not matter) |
| `onlyFriends` | show only the listed friends |
| `notify` | buzz when a friend comes online (on by default) |

Limits of the server widget, set by Discord: it lists at most 100 people, refreshes about once a minute and shows neither offline people nor those who appear offline. The agent asks only while the widget is visible on a phone, once every 30 seconds. The bot, once connected, follows changes live. Either way the PC needs an internet connection; the phone does not, as the agent passes the profile pictures on.

Muting the microphone or headphones in Discord works with a button using the `keys` action: set a shortcut under `Settings → Keybinds` in Discord and give the button the same one.

## Night mode

```json
"night": { "enabled": true, "from": "22:00", "to": "07:00", "dim": 0.5, "red": true, "page": "clock" }
```

During these hours the dashboard dims (`dim` 0–1), with `red` it shows red light only, and with `page` it turns to the chosen page when the night starts.

## Editor

**Ready-made pages:** the **+** next to the pages opens a gallery with pages for video editing (Premiere Pro, DaVinci Resolve), After Effects, streaming, coding, Teams meetings, music, gaming and a computer overview. A page added from it is an ordinary page, so every key and widget on it can be changed. The shortcuts are the programs' Windows defaults; the stream page presses F13–F24, which you assign to actions in OBS or Streamlabs yourself.

`http://localhost:47801/` (or the window of the Windows app) is the editor with a live preview of the phone: layout (drag widgets right in the preview, resize by the corner, add and delete them and pages), themes, colours, cards, wallpapers (with picture upload), font, the look of single pages, buttons (icon, colour, text, action, order), night mode, connection and language. Changes are saved automatically and show up on the phone right away.

The editor runs on a port of its own that is never forwarded to the phone. The phone can therefore only press buttons; what a button launches can be changed from the PC alone. Before its first change the editor saves the original config as `config.backup.json`. If the file was edited by hand and left with a mistake in it, the editor keeps that one as `config.broken.json` before it saves.

Everything the editor does can also be set by hand in `config.json`, as the rest of this part describes.

## Look

Your own pictures and fonts go into `%APPDATA%\StreamPhone\assets` (created automatically). In the config you refer to them by file name only, e.g. `"wall.jpg"` or `"icons/obs.png"`.

### Theme

`theme` is either a theme's name or an object that starts from a theme and changes what you need:

```json
"theme": {
  "preset": "glass",
  "colors": { "accent": "#ffd166" },
  "background": { "image": "wall.jpg", "fit": "cover", "dim": 0.25, "blur": 0 },
  "card": { "opacity": 0.45, "blur": 2.5, "radius": 3.4, "border": true },
  "font": { "family": "Georgia", "file": "MyFont.ttf" },
  "gap": 2,
  "fx": { "scene": "sakura", "overlay": "none", "corners": "plain", "glow": 0, "labels": "plain", "ink": false, "motion": true }
}
```

Built-in themes: `cyberpunk` (a red console on black), `hud` (white on black, like a technical poster), `crt` (a green tube screen), `mecha` (a cockpit with warning stripes), `sakura` (cherry blossom, light), `manga` (a comic page, light), `twilight` (a town at dusk), `citypop` (a striped sun over a grid), `lcd` (the grey-green glass of a pocket organiser, light), `lcdnight` (the same glass, dark), `pocket` (the four olive shades of a pocket console), `backlit` and `amber` (a lit display), `plasma` (orange on black), `onebit` (black on white with dithering), `midnight` (default), `graphite`, `ocean`, `forest`, `sunset`, `rose`, `paper` (light), `terminal`, `neon`, `cyber`, `redteam`, `blueteam`, `cotton`, `lavender`, `sage`, `peach`, `nightsky`, `candy`, `mono`, `coffee`, `luxe` (the three security looks: square panels, a monospaced face, a grid behind them), `glass`.

| Part | Items |
|---|---|
| `colors` | `bg`, `card`, `cardHi`, `line`, `text`, `dim`, `mute`, `accent`, `ok`, `warn`, `bad` |
| `background` | `image` (a file or URL), `fit` (`cover`, `contain`, `stretch`, `tile`), `dim` 0–1, `blur`, `fill` (a colour or CSS gradient) |
| `card` | `opacity` 0–1, `blur` (frosted glass under the card), `radius` (0 = square), `border`, `depth` (sheen and shadow) |
| `font` | `family` (a font on the phone), `file` (a `.ttf`, `.otf`, `.woff` or `.woff2` file) |
| `gap` | the space between widgets |
| `fx` | what gives a theme its character. `scene`: a drawing behind the widgets (`kanji`, `hud`, `tube`, `hazard`, `retrowave`, `dither`, `sakura`, `speedlines`, `twilight`, `none`); it shows in the gaps and through see-through cards, and a wallpaper of your own replaces it. `overlay`: drawn over the screen (`scanlines`, `crt`, `lcd`, `halftone`, `grain`, `none`). `corners`: `plain`, `cut`, `brackets`. `ink`: thick outlines with a hard shadow. `bezel`: a heavy outline with a thin line inside it, as on an old display. `glow` 0–1: glowing text. `labels`: how widget headings are written (`plain`, `slashes`, `brackets`, `dashes`, `prompt`). `motion`: `false` stops falling petals and the like, for a slow phone. |

Save your own named themes under `themes` and use them by name:

```json
"themes": { "mine": { "preset": "neon", "card": { "radius": 1 }, "gap": 3 } },
"theme": "mine"
```

### Page

A page can have its own theme (`"theme": "paper"`, which replaces the global one entirely) and its own wallpaper (`"background": "hills.jpg"` or an object as above; `null` turns the wallpaper off). `"icons"` at the root sets the animated icons on buttons: `{ "animate": false }` turns them off, `{ "mode": "loop" }` lets them move by themselves one after another (by default they move when pressed). `"dots": false` at the root of the config hides the page dots.

### Widget

Every widget can have a `style`:

```json
{ "id": "home-system", "type": "system", "x": 9, "y": 0, "w": 3, "h": 4,
  "style": { "background": "#000000", "opacity": 0.75, "accent": "#ff6fa3", "text": "#ffffff", "radius": 1, "border": false } }
```

Clock (`config`): `format` (`"24h"` or `"12h"`), `seconds`, `date`, `size`, `weight` (100–900), `color`, `font`, `align` (`left`, `center`, `right`).

Media player (`config`): `artBackground` (`false` stops tinting the card with the blurred album cover). System (`config`): `graph` (`false` hides the graph).

Deck (`config`):

| Option | Meaning |
|---|---|
| `pack` | a ready-made style with its own palette: `lcd`, `lcdnight`, `pocket`, `backlit`, `amber`, `plasma`, `onebit`, `cyberpunk`, `hud`, `crt`, `mecha`, `sakura`, `manga`, `twilight`, `citypop`, `cotton`, `lavender`, `sage`, `ocean`, `peach`, `mint`, `sunset`, `nightsky`, `candy`, `arcade`, `neon`, `cyber`, `terminal`, `retro`, `mono`, `paper`, `coffee`, `luxe`. Two-tone packs alternate a light and a dark key like a checkerboard. |
| `packColors` | `true`: the pack's colours win over the colours set on single keys (the editor's **Match the buttons to the theme** sets it) |
| `look` | `icon`, `glyph`, `tinted`, `filled` (see the button table) |
| `skin` | an ornament drawn into each key: `clouds`, `waves`, `hills`, `sparkles`, `bubbles`, `stars`, `hearts`, `petals`, `grid`, `scanlines`, `stripes`, `dots`, `halftone`, `dither`, `speedlines`, `hazard`, `circuit` |
| `frame` | `bevel` (a glossy rim), `outline`, `glow` (neon), `inset`, `double`, `ink` (a comic outline), `brackets` (marks in the corners), `bezel` (a display segment: an outline with a thin line inside) |
| `shape` | `rounded`, `squircle`, `circle`, `pill`, `square`, `cut` (two corners cut off) |
| `stroke` | line width of the icons, e.g. `1.4` (thin) to `2.8` (bold) |
| `iconScale` | icon size in per cent of the automatic one; `iconSize` sets it in `vmin` |
| `cols`, `rows` | the key grid, up to 12 columns; `rows` keeps the keys the same size however many there are |
| `gap` | `tight`, `normal`, `loose` |
| `square` | `true` keeps every key square |
| `labels` | `false` hides the labels |

Whatever a pack sets, the deck's own options and each key's own `color`, `look`, `skin` and `frame` win over it. The editor's **Buttons** tab shows all of it with previews, and the gallery behind **+** on the Layout tab has ready key grids from 3 × 2 to 8 × 6.

**Page grid:** a page lays its widgets out on 12 × 6 places, or on a finer `"grid": "18x9"` or `"24x12"`. Switching in the editor keeps the widgets where they are on the screen.

**Icons:** about 300 line icons in groups (stream, media, sound, apps, system, editing, symbols, arrows, development) and some 70 app logos (Discord, Twitch, YouTube, Spotify, Steam, OBS…). The editor has a search. The logos come from [Simple Icons](https://simpleicons.org/) (CC0); the brands belong to their owners.

A button:

| Item | Meaning |
|---|---|
| `label` | the text under the icon |
| `icon` | an icon's name (listed in the editor, or in `ui/src/lib/icons.ts`) |
| `image` | your own picture instead of the icon |
| `text` | big text instead of an icon, e.g. `"BRB"` or `"1"` |
| `caption` | a small line above the text, e.g. `"SCENE"` |
| `dot` | a coloured dot above the text (e.g. `"red"` for `LIVE`) |
| `color` | the colour of the icon or text |
| `look` | `icon` (a coloured tile with a white symbol), `glyph` (the symbol only), `tinted`, `filled` (the whole key coloured) |
| `skin`, `frame` | this key's own ornament and frame |
| `ink` | the colour of the symbol and label, where the look uses one |
| `background`, `labelColor` | the colour of the key and of its label |

Colours can be written as a code (`#ff453a`) or by name anywhere: `red`, `orange`, `yellow`, `green`, `mint`, `teal`, `cyan`, `blue`, `indigo`, `purple`, `pink`, `brown`, `gray`, `graphite`, `white`, `black`.

```json
{ "label": "", "caption": "SCENE", "text": "1", "color": "white", "action": { "do": "keys", "combo": "ctrl+alt+1" } },
{ "label": "", "text": "LIVE", "dot": "red", "look": "tinted", "color": "red", "action": { "do": "keys", "combo": "ctrl+alt+l" } }
```

## Development

```powershell
cargo run -p streamphone-agent   # the agent
cd ui; npm run dev               # the UI with hot reload; /ws is proxied to the agent
cargo test
```

The agent embeds the built UI from `ui/dist`, so `npm run build` has to run before the first `cargo build`.

The Windows installer (the result is in `target/release/bundle/nsis`):

```powershell
cargo build --release -p streamphone-agent
Copy-Item target/release/streamphone-agent.exe crates/app/bin/streamphone-agent-x86_64-pc-windows-msvc.exe
cd crates/app; npx @tauri-apps/cli@2 build
```

The Android app (the result is in `android/app/build/outputs/apk`); the project also opens in Android Studio:

```powershell
cd android; ./gradlew assembleRelease
```

Signing: the published APKs are signed with one particular debug key (they are not debuggable, though). The build takes it from `_predani/android-klic/debug.keystore` beside the checkout, or from `-PstreamphoneKeystore=<path>`; without it the APK is signed with the machine's own debug key, does not install over a published one, and the build says so. Once the project has a release key it goes into `signingConfigs` in `android/app/build.gradle.kts`; updating over an older install then needs one reinstall.

The HTTPS client used for Discord needs a C compiler. Where there is none, build the agent without it (`cargo build --no-default-features`); the Discord widget then reports Discord as unreachable.

## Licence

[MIT](LICENSE)
