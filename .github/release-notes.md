A guitar effects processor for **Windows** (ASIO) and **macOS** (CoreAudio). Both versions share one DSP engine and the same presets.

### Install

**Windows 10/11 x64.** Download `CrankUp-…-Windows-Setup.exe` and run it. It does not need administrator rights. You need the ASIO x64 driver for your interface, such as Focusrite USB ASIO. If SmartScreen warns about an unknown publisher, click **More info → Run anyway**.

**macOS 14 or later (Apple Silicon and Intel).** Open `CrankUp-…-macOS.dmg` and drag CrankUp into Applications. The app is not notarised by Apple, so macOS blocks the first launch. When it does, open **System Settings → Privacy & Security** and click **Open Anyway**. Allow access to audio input when you first start monitoring.

### What's new in 2.8.2

- **Tidier preset browser:** categories in an even segmented board, effect filters in an even grid under their own heading, and the empty chain as a footer button.

### What's new in 2.8.1

- **Your audio interface stays chosen.** Opening CrankUp with the interface unplugged no longer overwrites your device setting with the built-in microphone and speakers. A stand-in plays for that session only, and the window tells you.

### What's new in 2.8

- **Harmonizer:** a second voice in harmony with your single-note lines. Set the key and scale and pick the interval; thirds and sixths turn major or minor as the scale requires. The dry guitar is not delayed.
- **New preset browser:** categories across the top, presets in a grid, and effect filters (pick one or more effects to see only presets that use them all).
- **My Presets:** save your own sounds, then update, rename, duplicate, export or delete them. Save as New and Export are behind the arrow next to Save.
- **Two new tones:** Twin Lead Thirds and Octave Halo.

### Recently

- **2.7:** `.crankup` files have their own icon, and on Windows a double-click opens them in CrankUp.
- **2.6:** the cable-and-jack logo.
- **2.5:** sea-green labels and readouts, larger caps labels, clearer tiles and a tidier Settings sheet.

Still in 2.8.2: the cable logo and preset icons, Settings with System, Light and Dark, effect descriptions behind **ⓘ**, and 18 effects that run inside the audio driver callback.

Coming from Copperline (2.2 or earlier)? The Windows installer replaces it, and on first launch CrankUp brings over your last chain, audio devices and appearance. Older `.copper` presets still open.
