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

<img src="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/110-conversa-escuro.png" alt="ZapFast in dark mode: chat list, side rail, bubbles, reactions, voice messages, a document and a link preview">

**Light mode**

<img src="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/110-conversa-claro.png" alt="ZapFast in light mode: the same chat with the light theme">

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
    <td width="50%"><img src="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/121-configuracoes-conversas-claro.png" alt="Settings with search"><br><strong>Settings</strong><br>One list style, search, and the same inputs, buttons and dialogs everywhere.</td>
  </tr>
</table>

- **Dark and light from one layout.** Themes, bubble colour and wallpaper change colours only, never the layout.
- **Readable.** Text keeps a contrast of at least 4.5:1 and icons at least 3:1, in both modes.
- **Narrow windows too.** The layout still works at 480x720.
- **Made-up data.** Every screenshot comes from the built-in demo mode, so all names and pictures are fake.

### New in v0.22.2-9

**[Download for Windows and Linux](https://github.com/vitorbrex/zapfast/releases/tag/redesign-v0.22.2-9)** · **[See the screenshots of this version](https://github.com/vitorbrex/zapfast/tree/redesign-docs/docs/screenshots/v0.22.2-9)**

Based on ZapFast 0.22.2.

- [x] **Kept messages.** Turn it on in Settings > Chats and messages or photos that someone deletes stay in your chat with a "Deleted for everyone" mark that only you see. It is off by default.
- [x] **Edit with a preview.** The bubble changes as you type, on your own chat background. You can edit the caption of a photo, video or document too.
- [x] **Location with a real map.** Type an address or the name of a place and pick a suggestion. The bubble shows the map, the name as a link and the full address.
- [x] **Pinned messages.** A cleaner bar in the chat and a side panel with everything that is pinned.
- [x] **Message menu.** Reactions on top, actions below in clear groups.
- [x] **Quick reaction.** Move the pointer over a bubble and the reaction button appears.
- [x] **Voice messages.** You can tell which ones were played, and each one shows the right profile picture.
- [x] **Links and files.** Lighter bubbles with thinner lines.
- [x] **Honest ticks.** A message shows a clock until WhatsApp confirms it was sent.
- [x] **Photos keep their quality.** JPEG and PNG files are sent as they are.
- [x] **Lists in sync with WhatsApp.** Names, colours, order and chats go both ways between the app and your phone.
- [x] **List tag on the chat.** The chat list shows which list a chat is in, with its colour.
- [x] **List counter.** Each list shows how many chats it has.
- [x] **Recent searches.** They open when you click the search bar, and you can clear them. They stay on this computer.
- [x] **Mark all as read** from the menu at the top of the list.
- [x] **Chat menu in groups**, so each action is easier to find.
- [x] **Filters in New chat**, the same ones as in the chat list.
- [x] **Status.** Viewed updates have their own group and the side rail shows when there is something new. Click a profile picture with a ring to open that status.
- [x] **Business accounts.** See the cover picture and the business hours of a contact. If your own account is a business one, you can change its cover.
- [x] **Clearer settings.** Every setting has an icon and a shorter description, translated into the 15 languages of the app.
- [x] **Loading screen** with the progress of your chats.
- [x] **Fewer repeated notifications.** The app waits a second, so what you already read on the phone does not notify again.
- [x] **Updates from this redesign.** The app looks for new versions here, not in the main project.

<details>
<summary><strong>See the screenshots: chats and messages</strong></summary>

<table>
<tr>
<td width="50%"><a href="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/101-apagada-mantida-escuro.png"><img src="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/101-apagada-mantida-escuro.png" alt="Chat with a deleted message kept and marked"></a><br><strong>Kept messages</strong></td>
<td width="50%"><a href="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/102-editar-mensagem-claro.png"><img src="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/102-editar-mensagem-claro.png" alt="Edit window with the message preview"></a><br><strong>Edit with a preview</strong></td>
</tr>
<tr>
<td width="50%"><a href="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/103-localizacao-busca-claro.png"><img src="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/103-localizacao-busca-claro.png" alt="Location window with address suggestions"></a><br><strong>Search an address</strong></td>
<td width="50%"><a href="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/104-localizacao-enviada-escuro.png"><img src="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/104-localizacao-enviada-escuro.png" alt="Location bubble with the map and the address"></a><br><strong>Location with a real map</strong></td>
</tr>
<tr>
<td width="50%"><a href="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/105-fixadas-faixa-escuro.png"><img src="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/105-fixadas-faixa-escuro.png" alt="Pinned message bar in a chat"></a><br><strong>Pinned messages in the chat</strong></td>
<td width="50%"><a href="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/106-fixadas-painel-claro.png"><img src="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/106-fixadas-painel-claro.png" alt="Side panel with the pinned messages"></a><br><strong>Pinned messages panel</strong></td>
</tr>
<tr>
<td width="50%"><a href="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/107-menu-mensagem-claro.png"><img src="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/107-menu-mensagem-claro.png" alt="Message menu with reactions on top"></a><br><strong>Message menu</strong></td>
<td width="50%"><a href="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/108-reacao-rapida-escuro.png"><img src="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/108-reacao-rapida-escuro.png" alt="Reaction button beside a bubble"></a><br><strong>Quick reaction</strong></td>
</tr>
<tr>
<td width="50%"><a href="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/109-audio-ouvido-escuro.png"><img src="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/109-audio-ouvido-escuro.png" alt="Voice messages with played state and profile pictures"></a><br><strong>Voice messages</strong></td>
<td width="50%"><a href="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/110-conversa-claro.png"><img src="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/110-conversa-claro.png" alt="Chat with the lighter link and file bubbles"></a><br><strong>Links and files</strong></td>
</tr>
</table>

</details>

<details>
<summary><strong>See the screenshots: chat list and search</strong></summary>

<table>
<tr>
<td width="50%"><a href="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/111-etiqueta-lista-escuro.png"><img src="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/111-etiqueta-lista-escuro.png" alt="Chat list with the list tag on each chat"></a><br><strong>List tag on the chat</strong></td>
<td width="50%"><a href="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/112-pesquisas-recentes-claro.png"><img src="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/112-pesquisas-recentes-claro.png" alt="Recent searches under the search bar"></a><br><strong>Recent searches</strong></td>
</tr>
<tr>
<td width="50%"><a href="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/113-menu-lista-claro.png"><img src="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/113-menu-lista-claro.png" alt="Menu at the top of the chat list"></a><br><strong>Mark all as read</strong></td>
<td width="50%"><a href="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/114-menu-conversa-escuro.png"><img src="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/114-menu-conversa-escuro.png" alt="Chat menu with grouped actions"></a><br><strong>Chat menu in groups</strong></td>
</tr>
<tr>
<td width="50%"><a href="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/115-nova-conversa-filtros-escuro.png"><img src="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/115-nova-conversa-filtros-escuro.png" alt="New chat with filters"></a><br><strong>Filters in New chat</strong></td>
</tr>
</table>

</details>

<details>
<summary><strong>See the screenshots: status, business and loading</strong></summary>

<table>
<tr>
<td width="50%"><a href="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/116-status-lista-escuro.png"><img src="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/116-status-lista-escuro.png" alt="Status list with new and viewed groups"></a><br><strong>Status list</strong></td>
<td width="50%"><a href="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/117-status-aberto-claro.png"><img src="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/117-status-aberto-claro.png" alt="A status open in the viewer"></a><br><strong>Status viewer</strong></td>
</tr>
<tr>
<td width="50%"><a href="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/118-conta-comercial-claro.png"><img src="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/118-conta-comercial-claro.png" alt="Contact info with cover and business hours"></a><br><strong>Business account</strong></td>
<td width="50%"><a href="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/119-capa-comercial-escuro.png"><img src="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/119-capa-comercial-escuro.png" alt="Settings of a business account with its cover"></a><br><strong>Your business cover</strong></td>
</tr>
<tr>
<td width="50%"><a href="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/120-carregamento-escuro.png"><img src="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/120-carregamento-escuro.png" alt="Loading screen with progress"></a><br><strong>Loading screen</strong></td>
<td width="50%"><a href="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/121-configuracoes-conversas-claro.png"><img src="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/121-configuracoes-conversas-claro.png" alt="Chat settings with an icon on every row"></a><br><strong>Clearer settings</strong></td>
</tr>
<tr>
<td width="50%"><a href="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/122-configuracoes-portugues-claro.png"><img src="https://raw.githubusercontent.com/vitorbrex/zapfast/redesign-docs/docs/screenshots/122-configuracoes-portugues-claro.png" alt="Chat settings in Portuguese"></a><br><strong>Settings in your language</strong></td>
</tr>
</table>

</details>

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

**[Screenshots by version →](https://github.com/vitorbrex/zapfast/blob/redesign-docs/docs/screenshots/README.md)**
Each version has its own page, in dark and light. The design rules are in [DESIGN.md](DESIGN.md).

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
