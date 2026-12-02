<p align="center">
  <a href="https://khan-umirzakoff.github.io/shivir/"><img src="site/public/shivir-demo.gif" alt="Shivir: hold fn, speak, and the text lands where you type" width="720" /></a>
</p>

<h1 align="center">Shivir</h1>

<p align="center">
  <b>Gapiring. Shivir yozadi.</b><br />
  Uzbek-first dictation for macOS. Hold <kbd>fn</kbd>, speak, let go: the text lands where your cursor is.
</p>

<p align="center">
  <a href="https://github.com/khan-umirzakoff/shivir/releases/latest/download/Shivir-macOS-arm64.zip"><b>Download for macOS</b></a>
  ·
  <a href="https://khan-umirzakoff.github.io/shivir/">Website</a>
  ·
  <a href="https://github.com/khan-umirzakoff/shivir/releases">Releases</a>
</p>

## Install

Shivir runs on Macs with Apple Silicon.

1. Download `Shivir-macOS-arm64.zip` and open it.
2. Drag **Shivir** into **Applications**.
3. Open it. This build is not notarized by Apple yet, so the first time macOS says it cannot
   verify the app. Open **System Settings → Privacy & Security**, scroll down and click
   **Open Anyway**. You only do this once per version.
4. Allow the microphone and Accessibility when Shivir asks. Accessibility lets it paste the text
   into the app you are using.

`fn` shortcuts only work on Apple keyboards. With another keyboard, pick a shortcut made of
`ctrl`, `option`, `shift` or `command` in Shivir's settings.

## What it does

- **The pill.** A small bar at the bottom of the screen shows when Shivir listens, thinks and
  pastes.
- **Uzbek speech models on your Mac.** Download one in **Modellar** once; after that, dictation
  works without the internet.
- **Any app.** The text goes wherever you were typing: mail, chat, notes, the browser.
- **History.** Every dictation is kept in the app, with today's words and your streak.

## Build from source

See [BUILD.md](BUILD.md). The demo video is code in [`promo/`](promo/) and the website is in
[`site/`](site/).

## Credits

Shivir is built on [Handy](https://github.com/cjpais/Handy) by CJ Pais and its contributors (MIT).
Handy's own README, with its troubleshooting notes, is in
[docs/handy-readme.md](docs/handy-readme.md). The website's animated links come from
[Skiper UI](https://skiper-ui.com).

## License

[MIT](LICENSE)
