<sup> 🟢 repo update (il cursore del bottone <ins>Pick from screen</ins>, rimaneva attivo alla chiusura della gui, inserito anche ESC per toglierlo) tradotto in ita <ins>Pick from screen</ins> </sup>

# 🎨 Color Picker Pro (v1.1.0)
<img width="1252" height="992" alt="ColorPickerPro_BDJ9aGQM83" src="https://github.com/user-attachments/assets/d2521858-c58e-4d45-a999-b91ee00388b5" />


Utility desktop leggera e veloce per **Windows**, sviluppata con **Tauri v2 (Rust)**, **Svelte 5** e **TypeScript**, pensata per sviluppatori e designer.

Permette di campionare colori da qualsiasi punto dello schermo, estrarre tinte da immagini, testare codici colore al volo e copiare istantaneamente.

---

## ✨ Funzionalità principali

* **💧 Pick from Screen:** Legge il pixel sotto il cursore su tutto il desktop Windows tramite API Win32 (`GetPixel`), cambia il puntatore in un mirino di precisione ed è attivabile ovunque con **`Alt + C`**.
* **🖼️ Campionamento da Immagine:** Carica immagini locali (`PNG`, `JPG`, `WebP`, `SVG`) e campiona i colori direttamente dal canvas.
* **🧪 Testa & Converti (`Paste` / `Set`):** Incolla dagli appunti o scrivi un codice in qualsiasi formato (`HEX`, `rgb()`, `11;12;209`, `Color.FromArgb(...)`, nomi CSS) per applicarlo e convertirlo istantaneamente.
* **🎛️ Controlli Manuali:** Selettore colore nativo, input HEX modificabile e slider dedicati per **R, G, B** e **Alpha**.
* **💻 36 Formati Esportabili:** Web (`HEX`, `RGBA`, `RGB`, `HSL`, `HTML/CSS`, nome CSS), **C#** (RGB, ARGB, HEX Html, `0xAARRGGBB`, MAUI), **WPF**, **VB** (`11;12;209` e `RGB`), **VB6**, **C++**, **Java**, **Kotlin** (Android e Compose), **Python**, **JavaScript**, **Flutter**, **Swift**, **Unity**, **Rust**, **Pascal**, **Inno Setup**, **NSIS** (HEX1/HEX2), **AutoIt**, **ANSI** (`\033`, `\x1b`, `\u001b`, 256 colori), **CMYK**, **HSV**, **LCH** e **CIE LAB**.
* **📚 Tabella 148 Colori Standard CSS/HTML:** Ricercabile in tempo reale con copia rapida.
* **🌐 Multilingua (EN / IT):** Inglese predefinito con cambio rapido tramite bandierine e salvataggio automatico della preferenza.

---

## 🛠️ Plugin e Librerie Utilizzate

* **Plugin ufficiali Tauri v2:**
  * `tauri-plugin-clipboard-manager`: lettura e scrittura negli appunti di Windows (*Copia* e *Paste*).
  * `tauri-plugin-global-shortcut`: scorciatoia da tastiera globale `Alt + C`.
  * `tauri-plugin-opener`: apertura sicura di risorse esterne.
* **Crate Rust (Backend Windows):**
  * `windows`: accesso nativo alle API Win32 (`GetCursorPos`, `GetPixel`, `GetAsyncKeyState`, `SetSystemCursor`).
* **Pacchetti npm (Frontend):**
  * `colord`: conversioni matematiche tra spazi colore e plugin `names`, `cmyk`, `lch`, `lab`.
  * `css-color-names`: elenco dei 148 colori standard CSS/HTML.

---

## 🚀 Guida all'Installazione (Sviluppo e Build)

### 1. Prerequisiti di sistema (Windows)
* [Node.js](https://nodejs.org) (versione LTS)
* [Rust](https://rust-lang.org) (`rustup`)
* [Microsoft Visual Studio C++ Build Tools](https://microsoft.com)

### 2. Installazione delle dipendenze del progetto
Clona o apri la cartella del progetto nel terminale ed esegui:

```bash
npm install
```

### 3. Installazione manuale dei Plugin e Librerie (se ricrei da zero)
Se stai inizializzando un nuovo progetto Tauri v2 da zero, esegui questi comandi nella root:

```bash
# 1. Installa i plugin ufficiali Tauri v2
npm run tauri add clipboard-manager
npm run tauri add global-shortcut

# 2. Installa le librerie Frontend
npm install colord css-color-names

# 3. Aggiungi la crate Rust per le API grafiche di Windows
cd src-tauri
cargo add windows --features Win32_Foundation,Win32_UI_WindowsAndMessaging,Win32_Graphics_Gdi,Win32_UI_Input_KeyboardAndMouse
cd ..
```

### 4. Avvio in modalità sviluppo
```bash
npm run tauri dev
```

---

## 📦 Creazione dell'Eseguibile Finale (`ColorPickerPro.exe`)

Per compilare l'applicazione stand-alone e gli installer per Windows:

### Solo eseguibile (stand-alone)
Genera unicamente il file `ColorPickerPro.exe` senza creare i pacchetti di installazione:
```bash
npm run tauri build -- --no-bundle
```
> **Output:** `src-tauri/target/release/ColorPickerPro.exe`

### Eseguibile + Installer (`setup.exe` e `.msi`)
Compila l'applicazione completa dei relativi installer per la distribuzione:
```bash
npm run tauri build
```
> **Output:** `src-tauri/target/release/bundle/` (nelle sottocartelle `nsis/` e `msi/`)


Al termine della compilazione troverai:
* **Eseguibile portabile:** `src-tauri/target/release/ColorPickerPro.exe`
* **Installer Windows (NSIS):** `src-tauri/target/release/bundle/nsis/Color Picker Pro_1.1.0_x64-setup.exe`

---

## ⌨️ Scorciatoie

| Comando | Azione |
| :--- | :--- |
| **`Alt + C`** | Attiva **Pick from Screen** ovunque su Windows |
| **`Clic Sinistro`** | Cattura e copia il colore sotto il mirino |
| **`Invio`** | Applica il codice inserito nella barra *Testa codice* |

## 📥 Download e Utilizzo (Windows)

Non è necessario installare Rust o Node.js per usare l'applicazione: scarica la versione già compilata dalla sezione **[Releases](https://github.com/leonia976/Color-Picker-Pro/releases/download/v1.0.0/ColorPickerPro.7z)** del repository.

### Portabile 7z:
1. **Versione Portabile (`ColorPickerPro.7z`):**
   * Non richiede installazione.
   * Scarica e estrai il file `ColorPickerPro.7z`, salvalo dove preferisci (es. sul Desktop o in una cartella utility) e avvialo con un doppio clic.

### Requisiti di sistema
* **Sistema Operativo:** Windows 10 (versione 1809 o successiva) o Windows 11 (64-bit).
* **Runtime:** Microsoft Edge WebView2 (già preinstallato di serie su Windows 10/11).

> **Nota su Windows SmartScreen:** Trattandosi di un eseguibile compilato indipendentemente senza firma digitale a pagamento, al primo avvio Windows Defender SmartScreen potrebbe mostrare un avviso. Clicca su **"Ulteriori informazioni"** e poi su **"Esegui comunque"**.

