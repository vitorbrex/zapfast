<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/brand/logo-simbolo-escuro.svg">
    <img src="assets/brand/logo-simbolo-claro.svg" alt="ZapFast logo" width="88" height="88">
  </picture>
</p>

<h1 align="center">ZapFast</h1>

<p align="center"><strong>WhatsApp, native and fast.</strong><br>A lightweight WhatsApp app for Linux, macOS, and Windows.</p>

<p align="center">
  <a href="https://zapfast.rocks/download/"><strong>Download</strong></a> ·
  <a href="https://zapfast.rocks/getting-started/">Getting started</a> ·
  <a href="https://zapfast.rocks/using-zapfast/">User guide</a> ·
  <a href="CONTRIBUTING.md">Contribute</a>
</p>

<p align="center">
  <a href="Cargo.toml"><img src="https://img.shields.io/badge/Built_with-Rust-00a884" alt="Built with Rust"></a>
  <a href="https://zapfast.rocks/download/"><img src="https://img.shields.io/badge/Linux_%C2%B7_macOS_%C2%B7_Windows-24292f" alt="Linux, macOS, and Windows"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-00a884" alt="MIT license"></a>
</p>

ZapFast is a WhatsApp client written in Rust with
[egui](https://www.egui.rs) and [fastframe](https://fastframe.dev), the
framework behind a family of native desktop apps. It links to your phone as a
companion device through
[whatsapp-rust](https://github.com/oxidezap/whatsapp-rust) and has no browser
engine. In our Linux test it opens in under a second and uses about 200 MB of
idle RAM, against 1.13 GB for WhatsApp Web.
[See the measurements](https://zapfast.rocks/benchmarks/).

The interface is available in English, Chinese (Simplified and Traditional),
Dutch, French, German, Indonesian, Italian, Javanese, Polish, Portuguese
(Brazil and Portugal), Russian, Spanish, Sundanese, and Turkish.

**Dark mode**

<img src="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/01-chat-escuro.png" alt="ZapFast in dark mode: chat list, side rail, bubbles, reactions, voice messages, a document and a link preview">

**Light mode**

<img src="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/02-chat-claro.png" alt="ZapFast in light mode: the same chat with the light theme">

## What's new in this redesign

This branch gives ZapFast a new look. The whole app now runs on one design system: colours, type, spacing and components come from `src/theme.rs` and `src/ui/widgets.rs`, so every screen looks and behaves the same way, in dark and in light. It is still the same native Rust app, with the same features.

<table>
  <tr>
    <td width="50%"><img src="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/89-tema-personalizado-escuro.png" alt="Chat with a custom picture as the background"><br><strong>Your own chat theme</strong><br>Use any picture as the chat background. Bubble text keeps its contrast.</td>
    <td width="50%"><img src="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/90-todas-as-contas-claro.png" alt="Unread chats from every linked number in one list"><br><strong>Unread from every number</strong><br>One list with the unread chats of all your numbers. A small badge shows which number each message came in on.</td>
  </tr>
  <tr>
    <td width="50%"><img src="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/49-chamada-flutuante-escuro.png" alt="Floating call window"><br><strong>Floating call window</strong><br>Close the main window and the call goes on in a small window that stays on top.</td>
    <td width="50%"><img src="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/77-visor-video-claro.png" alt="Video open in the media viewer"><br><strong>Photo and video viewer</strong><br>Pictures and videos open in the same viewer, with one control bar.</td>
  </tr>
  <tr>
    <td width="50%"><img src="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/86-grupo-info-escuro.png" alt="Group info with the member list"><br><strong>Group and contact info</strong><br>Members, media and actions in one panel.</td>
    <td width="50%"><img src="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/28-configuracoes-claro.png" alt="Settings with search"><br><strong>Settings</strong><br>One list style, search, and the same inputs, buttons and dialogs everywhere.</td>
  </tr>
</table>

- **Dark and light from one layout.** Themes, bubble colour and wallpaper change colours only, never the layout.
- **Readable.** Text keeps a contrast of at least 4.5:1 and icons at least 3:1, in both modes.
- **Narrow windows too.** The layout still works at 480x720.
- **Made-up data.** Every screenshot comes from the built-in demo mode, so all names and pictures are fake.

### Latest fixes

Issues reported on the main project, fixed in this branch:

- **Group photo** ([#1451](https://github.com/crmne/zapfast/issues/1451)): a click opens it full size; change or remove it from the right-click menu.
- **Pin duration** ([#1453](https://github.com/crmne/zapfast/issues/1453)): choose 24 hours, 7 days or 30 days when you pin a message.
- **Message any number** ([#1462](https://github.com/crmne/zapfast/issues/1462)): New chat offers to message a phone number that is not in your contacts.
- **Copy** ([#1462](https://github.com/crmne/zapfast/issues/1462)): when part of a message's text is selected, Copy takes only that text.
- **No accidental selection**: selecting messages starts only from an explicit action, never from a drag.
- **Save as** ([#1435](https://github.com/crmne/zapfast/issues/1435)): the dialog reopens in the folder you saved to last.
- **No double downloads** ([#1464](https://github.com/crmne/zapfast/issues/1464)): an attachment already saved is reused instead of downloaded again.
- **Back from the tray on Windows** ([#1459](https://github.com/crmne/zapfast/issues/1459)): a second launch can bring the window waiting in the tray to the front.
- **Call icons**: calls in the chat list show a phone or camera icon, red when missed.

**[See all the screenshots, dark and light →](https://github.com/vitorbrex/zapfast/tree/redesign-docs/docs/screenshots)**
Click the link to open the folder with every screen of the redesign. The design rules are in [DESIGN.md](DESIGN.md).

This is still work in progress. Some parts still need work, and I will keep sending updates. Feedback is welcome in [crmne/zapfast#1455](https://github.com/crmne/zapfast/issues/1455).

<details>
<summary><strong>Watch ZapFast in action</strong></summary>

https://github.com/user-attachments/assets/2bf86b54-45fc-4add-8de7-c426c3cdad9b

</details>

[Features](#your-chats-on-your-desktop) · [Install](#install) · [Link your phone](#link-your-phone) · [Help](#guides-and-help)

## Your chats, on your desktop

| Feature | What you can do |
|---|---|
| **Messages** | Send formatted text, replies, edits, reactions, forwards, pictures, files, stickers, GIFs, polls, and voice messages. |
| **Media in the chat** | Play voice messages, videos, round video messages, GIFs, and animated stickers in place. |
| **Your history** | Keep your chats in an encrypted archive on this computer, fetch older messages from your phone as you scroll, and export locally saved chat history as text or a ZIP with downloaded attachments. |
| **Several numbers** | Link more than one WhatsApp number and switch between them in one window. |
| **Desktop controls** | Use keyboard shortcuts, select and copy text across messages, and stay linked in the tray with notifications. |
| **Themes** | Choose light, dark, system appearance, or custom colours. On Omarchy, follow your desktop theme. |
| **Privacy** | Hide locked chats behind a code, or the whole window behind an app lock. Nothing goes to a server of ours. |

## Install

On Linux and macOS, run:

```sh
curl -fsSL https://zapfast.rocks/install | sh
```

On Linux it adds Plenty's signed package repository and installs ZapFast,
so it updates with your system; on a Mac it uses Homebrew. On Windows, run
the installer from the [Download page](https://zapfast.rocks/download/#windows).
If none of that fits, the Download page has
[every other way to install](https://zapfast.rocks/download/#if-the-installer-doesnt-work),
and [Getting started](https://zapfast.rocks/getting-started/) shows how to
build from source.

## Link your phone

1. Open ZapFast. It shows a QR code.
2. On your phone, open WhatsApp, then **Settings**, **Linked devices**,
   **Link a device**, and scan the code. Or click **Link with phone number**
   and enter the eight-character code on your phone.
3. Your recent chats arrive from the phone. Older messages follow as you
   scroll up.

The link survives restarts, and your phone does not need to stay online to
read what ZapFast has already stored. See
[Getting started](https://zapfast.rocks/getting-started/) for the full
walkthrough and [How it links](https://zapfast.rocks/how-it-links/) for the
details.

## Guides and help

The complete guide lives at **[zapfast.rocks](https://zapfast.rocks/)**.

| You want to… | Read |
|---|---|
| Know what ZapFast does and does not do yet | [What is ZapFast?](https://zapfast.rocks/what-is-zapfast/) |
| Link your phone or build from source | [Getting started](https://zapfast.rocks/getting-started/) |
| Learn messages, stickers, polls, and shortcuts | [Using ZapFast](https://zapfast.rocks/using-zapfast/) |
| Find settings, stored files, encryption, the app lock, and updates | [Settings and files](https://zapfast.rocks/settings-and-files/) |
| Make your own theme | [Making a theme](https://zapfast.rocks/themes/) |
| Understand what stays on this computer | [How it links](https://zapfast.rocks/how-it-links/) |
| Understand account risk | [Account safety](https://zapfast.rocks/what-is-zapfast/#account-safety) |
| Report a bug or propose a feature | Read [Contributing](CONTRIBUTING.md), then use the [issue forms](https://github.com/crmne/zapfast/issues/new/choose). |

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) before opening an issue or pull
request. To look at the interface without a WhatsApp account, run:

```sh
cargo run --features demo -- --demo
```

[AGENTS.md](AGENTS.md) describes the architecture, [DEMO.md](DEMO.md) the
demo pages, screenshots, and recorded tours, and
[PACKAGING.md](PACKAGING.md) releases and packages.

Native notifications use Fastframe on Linux, macOS and Windows. ZapFast keeps
its account/chat routing, privacy settings, notification limits and sound
previews. Clicks open the announced message; reading a chat withdraws its
tracked notifications. OS permissions and notification presentation still apply.


## More native apps

**Want Spotify just as fast and native?** [Spotifast](https://spotifast.rocks)
is ZapFast's sibling. Both are built on
[fastframe](https://fastframe.dev).

## Acknowledgements

ZapFast uses [whatsapp-rust](https://github.com/oxidezap/whatsapp-rust),
[egui](https://www.egui.rs), [fastframe](https://fastframe.dev), the
[Inter](https://rsms.me/inter/) typeface and Noto Color Emoji (OFL), and
[Lucide](https://lucide.dev) icons (ISC), also used for the chat wallpaper
doodles. The notification sounds are [Pidgin](https://pidgin.im)'s, under the
GPL-2.0 (see `assets/sounds/`).

ZapFast is an unofficial client and is not affiliated with WhatsApp or Meta.
Using an unofficial client may be against WhatsApp's terms of service and
could get an account suspended. Use it at your own risk. WhatsApp is a
trademark of WhatsApp LLC.

Licensed under the [MIT License](LICENSE).

## Star history

<a href="https://www.star-history.com/?repos=crmne%2Fzapfast&amp;type=date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=crmne/zapfast&amp;type=date&amp;theme=dark">
    <img alt="ZapFast GitHub stars over time" src="https://api.star-history.com/chart?repos=crmne/zapfast&amp;type=date">
  </picture>
</a>
