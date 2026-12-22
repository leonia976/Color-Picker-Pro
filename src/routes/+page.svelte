<script lang="ts">
  import { onMount, onDestroy } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { writeText, readText } from "@tauri-apps/plugin-clipboard-manager";
  import { register, unregister } from "@tauri-apps/plugin-global-shortcut";
  import { colord, extend } from "colord";
  import namesPlugin from "colord/plugins/names";
  import cmykPlugin from "colord/plugins/cmyk";
  import lchPlugin from "colord/plugins/lch";
  import labPlugin from "colord/plugins/lab";
  import cssColorsObj from "css-color-names";

  extend([namesPlugin, cmykPlugin, lchPlugin, labPlugin]);

  function getInitialLang(): boolean {
    if (typeof localStorage !== "undefined") {
      const saved = localStorage.getItem("color-picker-lang");
      if (saved === "it") return true;
      if (saved === "en") return false;
    }
    return false;
  }

  let isItalian = $state(getInitialLang());

  function toggleLanguage() {
    isItalian = !isItalian;
    localStorage.setItem("color-picker-lang", isItalian ? "it" : "en");
  }

  let t = $derived(
    isItalian
      ? {
          subtitle: "Premi Alt + C ovunque su Windows per catturare (ESC annulla)",
          loadImg: "🖼️ Carica Immagine",
          pickBtn: "Seleziona dallo schermo",
          pickingBtn: "Clicca o ESC...",
          recent: "Recenti:",
          testCode: "Testa codice:",
          testPlaceholder: "Incolla HEX, rgb(...), 11;12;209, red...",
          paste: "📋 Paste",
          set: "Set",
          imgHint: "Clicca su un punto dell'immagine per catturare il colore:",
          closeImg: "✕ Chiudi immagine",
          closestCss: "Nome CSS simile",
          copy: "Copia",
          copied: "Copiato:",
          applied: "Colore applicato!",
          invalid: "Formato non valido!",
          tableTitle: "Colori Standard CSS / HTML",
          searchPlaceholder: "Cerca per nome (es. Crimson) o codice (#FF)...",
          colColor: "Colore",
          colName: "Nome",
          colAction: "Azione"
        }
      : {
          subtitle: "Press Alt + C anywhere on Windows to pick (ESC to cancel)",
          loadImg: "🖼️ Load Image",
          pickBtn: "Pick from Screen",
          pickingBtn: "Click or ESC...",
          recent: "Recent:",
          testCode: "Test code:",
          testPlaceholder: "Paste HEX, rgb(...), 11;12;209, red...",
          paste: "📋 Paste",
          set: "Set",
          imgHint: "Click anywhere on the image to pick a color:",
          closeImg: "✕ Close image",
          closestCss: "Closest CSS Name",
          copy: "Copy",
          copied: "Copied:",
          applied: "Color applied!",
          invalid: "Invalid format!",
          tableTitle: "Standard CSS / HTML Colors",
          searchPlaceholder: "Search by name (e.g. Crimson) or code (#FF)...",
          colColor: "Color",
          colName: "Name",
          colAction: "Action"
        }
  );

  const cssColorList = Object.entries(cssColorsObj)
    .map(([name, hex]) => ({
      name: name.charAt(0).toUpperCase() + name.slice(1),
      hex
    }))
    .sort((a, b) => a.name.localeCompare(b.name));

  let baseHex = $state("#3b82f6");
  let alpha = $state(1);
  let isPicking = $state(false);
  let searchQuery = $state("");
  let copiedFeedback = $state("");
  let testColorInput = $state("");
  let history = $state<string[]>(["#3B82F6", "#10B981", "#F59E0B", "#EF4444"]);
  let selectedLang = $state("csharp_rgb");

  let uploadedImage = $state<string | null>(null);
  let canvasEl = $state<HTMLCanvasElement | null>(null);
  let fileInputEl = $state<HTMLInputElement | null>(null);

  let currentColor = $derived(colord(baseHex).alpha(alpha));
  let rgbValues = $derived(currentColor.toRgb());
  let hexString = $derived(currentColor.toHex().toUpperCase());
  let rgbaString = $derived(currentColor.toRgbString());
  let rgbString = $derived(currentColor.alpha(1).toRgbString());
  let hslString = $derived(currentColor.toHslString());
  let closestCssName = $derived(currentColor.toName({ closest: true }) || "Custom");

  let codeFormats = $derived.by(() => {
    const { r, g, b, a } = rgbValues;
    const alpha255 = Math.round(a * 255);
    const aa = alpha255.toString(16).padStart(2, "0").toUpperCase();
    const hexClean = hexString.replace("#", "").slice(0, 6);
    const hex7 = hexString.slice(0, 7);
    const rr = hexClean.slice(0, 2);
    const gg = hexClean.slice(2, 4);
    const bb = hexClean.slice(4, 6);

    const rf = (r / 255).toFixed(2);
    const gf = (g / 255).toFixed(2);
    const bf = (b / 255).toFixed(2);
    const af = a.toFixed(2);
    const lab = currentColor.toLab();
    const hsv = currentColor.toHsv();
    const ansi256 = 16 + 36 * Math.round((r / 255) * 5) + 6 * Math.round((g / 255) * 5) + Math.round((b / 255) * 5);

    return {
      csharp_rgb: `Color.FromArgb(${r}, ${g}, ${b})`,
      csharp_argb: `Color.FromArgb(${alpha255}, ${r}, ${g}, ${b})`,
      csharp_hex_html: `ColorTranslator.FromHtml("${hex7}")`,
      csharp_hex_int: `Color.FromArgb(unchecked((int)0x${aa}${hexClean}))`,
      csharp_maui: `Color.FromArgb("${hexString}")`,
      wpf: `#${aa}${hexClean}`,
      vb_prop: `${r};${g};${b}`,
      vb_rgb: `RGB(${r}, ${g}, ${b})`,
      vb6: `&H00${bb}${gg}${rr}&`,
      cpp: `RGB(${r}, ${g}, ${b})`,
      java: `new Color(${r}, ${g}, ${b})`,
      java_rgba: `new Color(${r}, ${g}, ${b}, ${alpha255})`,
      kotlin_android: `Color.argb(${alpha255}, ${r}, ${g}, ${b})`,
      kotlin_compose: `Color(0x${aa}${hexClean})`,
      python: `(${r}, ${g}, ${b})`,
      js: `"${rgbaString}"`,
      flutter: `Color(0x${aa}${hexClean})`,
      swift: `Color(red: ${rf}, green: ${gf}, blue: ${bf}, opacity: ${af})`,
      unity: `new Color(${rf}f, ${gf}f, ${bf}f, ${af}f)`,
      rust: `Color32::from_rgba_unmultiplied(${r}, ${g}, ${b}, ${alpha255})`,
      pascal: `$00${bb}${gg}${rr}`,
      innosetup: `$${bb}${gg}${rr}`,
      nsis_hex: `${hexClean}`,
      nsis_0x: `0x${hexClean}`,
      autoit: `0x${hexClean}`,
      ansi_fg: `"\\033[38;2;${r};${g};${b}m"`,
      ansi_bg: `"\\033[48;2;${r};${g};${b}m"`,
      ansi_cs_fg: `"\\x1b[38;2;${r};${g};${b}m"`,
      ansi_cs_bg: `"\\x1b[48;2;${r};${g};${b}m"`,
      ansi_u_fg: `"\\u001b[38;2;${r};${g};${b}m"`,
      ansi_u_bg: `"\\u001b[48;2;${r};${g};${b}m"`,
      ansi_256: `"\\033[38;5;${ansi256}m"`,
      cmyk: currentColor.toCmykString(),
      hsv: `hsv(${hsv.h}, ${hsv.s}%, ${hsv.v}%)`,
      lch: currentColor.toLchString(),
      lab: `lab(${lab.l}% ${lab.a} ${lab.b})`
    } as Record<string, string>;
  });

  let filteredColors = $derived(
    cssColorList.filter((c) => {
      const q = searchQuery.toLowerCase().trim();
      if (!q) return true;
      return c.name.toLowerCase().includes(q) || c.hex.toLowerCase().includes(q);
    })
  );
  onMount(async () => {
    try {
      await register("Alt+C", (event) => {
        if (event.state === "Pressed") startScreenPick();
      });
    } catch (e) {
      console.error("Errore shortcut:", e);
    }
  });

  onDestroy(async () => {
    try {
      await unregister("Alt+C");
      await invoke("set_picker_cursor", { active: false });
    } catch (_) {}
  });

  function updateChannel(channel: "r" | "g" | "b", value: number) {
    const { r, g, b } = rgbValues;
    baseHex = colord({ r, g, b, [channel]: value }).toHex();
  }

  function handleHexInput(e: Event) {
    const val = (e.target as HTMLInputElement).value.trim();
    const formatted = val.startsWith("#") ? val : `#${val}`;
    if (colord(formatted).isValid()) {
      baseHex = colord(formatted).toHex();
    }
  }

  function applyTestColor() {
    let raw = testColorInput.trim();
    if (!raw) return;

    const nums = raw.match(/\d+/g);
    if (raw.includes(";") && nums && nums.length >= 3) {
      raw = `rgb(${nums[0]}, ${nums[1]}, ${nums[2]})`;
    } else if (raw.toLowerCase().includes("fromargb") && nums) {
      if (nums.length === 4) {
        alpha = +(Number(nums[0]) / 255).toFixed(2);
        raw = `rgb(${nums[1]}, ${nums[2]}, ${nums[3]})`;
      } else if (nums.length === 3) {
        raw = `rgb(${nums[0]}, ${nums[1]}, ${nums[2]})`;
      }
    } else if (raw.startsWith("0x") && raw.length === 8) {
      raw = `#${raw.slice(2)}`;
    }

    const parsed = colord(raw);
    if (parsed.isValid()) {
      baseHex = parsed.toHex();
      if (!raw.toLowerCase().includes("fromargb")) {
        alpha = parsed.alpha();
      }
      addToHistory(baseHex);
      copiedFeedback = t.applied;
      setTimeout(() => (copiedFeedback = ""), 1500);
    } else {
      copiedFeedback = t.invalid;
      setTimeout(() => (copiedFeedback = ""), 2000);
    }
  }

  async function pasteAndTest() {
    try {
      const clip = await readText();
      if (clip) {
        testColorInput = clip.trim();
        applyTestColor();
      }
    } catch (err) {
      console.error("Errore lettura appunti:", err);
    }
  }

  function clearTestInput() {
    testColorInput = "";
  }

  function addToHistory(hex: string) {
    const upper = hex.toUpperCase();
    history = [upper, ...history.filter((h) => h !== upper)].slice(0, 10);
  }

  async function copyColor(text: string) {
    try {
      await writeText(text);
      copiedFeedback = `${t.copied} ${text}`;
      setTimeout(() => (copiedFeedback = ""), 2000);
    } catch (err) {
      console.error("Errore copia:", err);
    }
  }

  async function startScreenPick() {
    if (isPicking) return;
    isPicking = true;
    const previousHex = baseHex;
    await invoke("set_picker_cursor", { active: true });

    setTimeout(() => {
      const interval = setInterval(async () => {
        try {
          const cancelled = await invoke<boolean>("is_pick_cancelled");
          if (cancelled) {
            clearInterval(interval);
            isPicking = false;
            baseHex = previousHex;
            await invoke("set_picker_cursor", { active: false });
            return;
          }

          const [r, g, b] = await invoke<[number, number, number]>("get_pixel_at_cursor");
          baseHex = colord({ r, g, b }).toHex();

          const clicked = await invoke<boolean>("is_left_mouse_down");
          if (clicked) {
            clearInterval(interval);
            isPicking = false;
            await invoke("set_picker_cursor", { active: false });

            const finalHex = colord({ r, g, b }).toHex().toUpperCase();
            addToHistory(finalHex);
            copyColor(finalHex);

            const win = getCurrentWindow();
            await win.unminimize();
            await win.setFocus();
          }
        } catch (e) {
          console.error(e);
        }
      }, 30);
    }, 250);
  }

  function handleImageUpload(e: Event) {
    const file = (e.target as HTMLInputElement).files?.[0];
    if (!file) return;
    const url = URL.createObjectURL(file);
    uploadedImage = url;

    const img = new Image();
    img.onload = () => {
      if (!canvasEl) return;
      canvasEl.width = img.width;
      canvasEl.height = img.height;
      const ctx = canvasEl.getContext("2d", { willReadFrequently: true });
      ctx?.drawImage(img, 0, 0);
    };
    img.src = url;
  }

  function pickFromImage(e: MouseEvent, shouldCopy: boolean) {
    if (!canvasEl) return;
    const rect = canvasEl.getBoundingClientRect();
    const x = Math.floor((e.clientX - rect.left) * (canvasEl.width / rect.width));
    const y = Math.floor((e.clientY - rect.top) * (canvasEl.height / rect.height));
    const ctx = canvasEl.getContext("2d", { willReadFrequently: true });
    if (!ctx) return;

    const [r, g, b] = ctx.getImageData(x, y, 1, 1).data;
    const hex = colord({ r, g, b }).toHex().toUpperCase();
    baseHex = hex;

    if (shouldCopy) {
      addToHistory(hex);
      copyColor(hex);
    }
  }

  function selectPreset(hex: string) {
    baseHex = hex;
    addToHistory(hex);
    copyColor(hex.toUpperCase());
  }
</script>
<main class="container">
  {#if copiedFeedback}
    <div class="toast">{copiedFeedback}</div>
  {/if}

  <header>
    <div>
      <h1>Color Picker Pro</h1>
      <span class="subtitle">{t.subtitle}</span>
    </div>
    <div class="header-actions">
      <button class="lang-toggle" onclick={toggleLanguage} title="Switch Language">
        {#if isItalian}
          <svg width="16" height="11" viewBox="0 0 3 2" class="flag-icon">
            <rect width="1" height="2" x="0" fill="#009246" />
            <rect width="1" height="2" x="1" fill="#ffffff" />
            <rect width="1" height="2" x="2" fill="#ce2b37" />
          </svg>
          <span>IT</span>
        {:else}
          <svg width="16" height="11" viewBox="0 0 60 30" class="flag-icon">
            <rect width="60" height="30" fill="#012169" />
            <path d="M0,0 L60,30 M60,0 L0,30" stroke="#ffffff" stroke-width="6" />
            <path d="M30,0 v30 M0,15 h60" stroke="#ffffff" stroke-width="10" />
            <path d="M30,0 v30 M0,15 h60" stroke="#C8102E" stroke-width="6" />
          </svg>
          <span>EN</span>
        {/if}
      </button>
      <input type="file" accept="image/*" bind:this={fileInputEl} onchange={handleImageUpload} hidden />
      <button class="img-btn" onclick={() => fileInputEl?.click()}>{t.loadImg}</button>
      <button class={["pick-btn", { active: isPicking }]} onclick={startScreenPick}>
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
          <path d="m2 22 1-1h3l9-9" />
          <path d="M3 21v-3l9-9" />
          <path d="m15 6 3.4-3.4a2.1 2.1 0 1 1 3 3L18 9l.4.4a2.1 2.1 0 1 1-3 3l-3.8-3.8a2.1 2.1 0 1 1 3-3l.4.4Z" />
        </svg>
        <span>{isPicking ? t.pickingBtn : t.pickBtn}</span>
      </button>
    </div>
  </header>

  <div class="history-bar">
    <span class="label">{t.recent}</span>
    <div class="history-list">
      {#each history as hColor}
        <button
          class="history-swatch"
          style="background-color: {hColor};"
          title={hColor}
          onclick={() => selectPreset(hColor)}
        ></button>
      {/each}
    </div>
  </div>

  <div class="test-bar">
    <span class="label">{t.testCode}</span>
    <input
      type="text"
      bind:value={testColorInput}
      onkeydown={(e) => e.key === "Enter" && applyTestColor()}
      placeholder={t.testPlaceholder}
    />
    <button onclick={pasteAndTest}>{t.paste}</button>
    {#if testColorInput}
      <button onclick={clearTestInput}>✕</button>
    {/if}
    <button class="set-btn" onclick={applyTestColor}>{t.set}</button>
  </div>

  {#if uploadedImage}
    <div class="image-viewer">
      <div class="image-bar">
        <span class="label">{t.imgHint}</span>
        <button onclick={() => (uploadedImage = null)}>{t.closeImg}</button>
      </div>
      <canvas
        bind:this={canvasEl}
        onmousemove={(e) => pickFromImage(e, false)}
        onclick={(e) => pickFromImage(e, true)}
      ></canvas>
    </div>
  {/if}

  <section class="picker-card">
    <div class="preview-box">
      <div class="checkerboard">
        <div class="color-fill" style="background-color: {rgbaString};"></div>
      </div>
      <div class="controls">
        <div class="hex-input-row">
          <input type="color" bind:value={baseHex} onchange={() => addToHistory(baseHex)} />
          <input type="text" class="hex-text" value={hexString} onchange={handleHexInput} placeholder="#3B82F6" />
        </div>
        <label class="slider-row">
          <span class="ch-r">R ({rgbValues.r})</span>
          <input type="range" min="0" max="255" value={rgbValues.r} oninput={(e) => updateChannel("r", +e.currentTarget.value)} />
        </label>
        <label class="slider-row">
          <span class="ch-g">G ({rgbValues.g})</span>
          <input type="range" min="0" max="255" value={rgbValues.g} oninput={(e) => updateChannel("g", +e.currentTarget.value)} />
        </label>
        <label class="slider-row">
          <span class="ch-b">B ({rgbValues.b})</span>
          <input type="range" min="0" max="255" value={rgbValues.b} oninput={(e) => updateChannel("b", +e.currentTarget.value)} />
        </label>
        <label class="slider-row">
          <span>A ({Math.round(alpha * 100)}%)</span>
          <input type="range" min="0" max="1" step="0.01" bind:value={alpha} />
        </label>
      </div>
    </div>

    <div class="formats-list">
      <div class="format-row">
        <span class="label">{t.closestCss}</span>
        <code>{closestCssName}</code>
        <button onclick={() => copyColor(closestCssName)}>{t.copy}</button>
      </div>
      <div class="format-row">
        <span class="label">HEX</span>
        <code>{hexString}</code>
        <button onclick={() => copyColor(hexString)}>{t.copy}</button>
      </div>
      <div class="format-row">
        <span class="label">RGBA</span>
        <code>{rgbaString}</code>
        <button onclick={() => copyColor(rgbaString)}>{t.copy}</button>
      </div>
      <div class="format-row">
        <span class="label">RGB</span>
        <code>{rgbString}</code>
        <button onclick={() => copyColor(rgbString)}>{t.copy}</button>
      </div>
      <div class="format-row">
        <span class="label">HSL</span>
        <code>{hslString}</code>
        <button onclick={() => copyColor(hslString)}>{t.copy}</button>
      </div>
      <div class="format-row">
        <span class="label">HTML / CSS</span>
        <code>color: {hexString};</code>
        <button onclick={() => copyColor(`color: ${hexString};`)}>{t.copy}</button>
      </div>
      <div class="format-row">
        <select class="lang-select" bind:value={selectedLang}>
          <option value="csharp_rgb">C# (RGB)</option>
          <option value="csharp_argb">C# (ARGB)</option>
          <option value="csharp_hex_html">C# (HEX Html)</option>
          <option value="csharp_hex_int">C# (0xAARRGGBB)</option>
          <option value="csharp_maui">C# MAUI (HEX)</option>
          <option value="wpf">WPF / XAML</option>
          <option value="vb_prop">VB (11;12;209)</option>
          <option value="vb_rgb">VB (RGB)</option>
          <option value="vb6">VB6 / VBA</option>
          <option value="cpp">C++ (Win32)</option>
          <option value="java">Java (RGB)</option>
          <option value="java_rgba">Java (RGBA)</option>
          <option value="kotlin_android">Kotlin (Android)</option>
          <option value="kotlin_compose">Kotlin (Compose)</option>
          <option value="python">Python</option>
          <option value="js">JavaScript</option>
          <option value="flutter">Flutter / Dart</option>
          <option value="swift">Swift / iOS</option>
          <option value="unity">Unity (C#)</option>
          <option value="rust">Rust (egui)</option>
          <option value="pascal">Pascal / Delphi</option>
          <option value="innosetup">Inno Setup</option>
          <option value="nsis_hex">NSIS (HEX1)</option>
          <option value="nsis_0x">NSIS (HEX2)</option>
          <option value="autoit">AutoIt</option>
          <option value="ansi_fg">ANSI Testo (\033)</option>
          <option value="ansi_bg">ANSI Sfondo (\033)</option>
          <option value="ansi_cs_fg">ANSI C# Testo (\x1b)</option>
          <option value="ansi_cs_bg">ANSI C# Sfondo (\x1b)</option>
          <option value="ansi_u_fg">ANSI Unicode Testo</option>
          <option value="ansi_u_bg">ANSI Unicode Sfondo</option>
          <option value="ansi_256">ANSI 256 Colori</option>
          <option value="cmyk">CMYK (Stampa)</option>
          <option value="hsv">HSV / HSB</option>
          <option value="lch">LCH</option>
          <option value="lab">CIE LAB</option>
        </select>
        <code>{codeFormats[selectedLang]}</code>
        <button onclick={() => copyColor(codeFormats[selectedLang])}>{t.copy}</button>
      </div>
    </div>
  </section>

  <section class="table-section">
    <div class="table-header">
      <h2>{t.tableTitle} ({cssColorList.length})</h2>
      <input type="text" placeholder={t.searchPlaceholder} bind:value={searchQuery} />
    </div>

    <div class="table-wrapper">
      <table>
        <thead>
          <tr>
            <th>{t.colColor}</th>
            <th>{t.colName}</th>
            <th>HEX</th>
            <th>RGB</th>
            <th>{t.colAction}</th>
          </tr>
        </thead>
        <tbody>
          {#each filteredColors as item (item.hex + item.name)}
            <tr onclick={() => selectPreset(item.hex)}>
              <td><span class="swatch" style="background-color: {item.hex};"></span></td>
              <td class="name-cell">{item.name}</td>
              <td><code>{item.hex.toUpperCase()}</code></td>
              <td><code>{colord(item.hex).toRgbString()}</code></td>
              <td>
                <button class="mini-btn" onclick={(e) => { e.stopPropagation(); selectPreset(item.hex); }}>{t.copy}</button>
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  </section>
</main>
<style>
  :global(:root) { color-scheme: dark; }

  :global(html, body) {
    margin: 0; padding: 0; height: 100%; overflow: hidden;
    font-family: "Segoe UI", system-ui, sans-serif;
    background-color: #121214; color: #e4e4e7; font-size: 16px; user-select: none;
  }

  .container {
    display: flex; flex-direction: column; height: 100vh;
    width: 100%; max-width: 100%; box-sizing: border-box; padding: 10px 14px;
  }

  header { display: flex; justify-content: space-between; align-items: center; margin-bottom: 8px; flex-shrink: 0; }
  h1 { font-size: 1.15rem; margin: 0; }
  .subtitle { font-size: 0.78rem; color: #a1a1aa; }
  .header-actions { display: flex; gap: 6px; align-items: center; }

  .lang-toggle, .img-btn {
    display: inline-flex; align-items: center; gap: 6px;
    background: #27272a; color: #e4e4e7; border: 1px solid #3f3f46;
    padding: 5px 9px; border-radius: 5px; font-size: 0.76rem; font-weight: 600; cursor: pointer;
  }
  .lang-toggle:hover, .img-btn:hover { background: #3f3f46; }
  .flag-icon { border-radius: 2px; box-shadow: 0 0 1px rgba(0, 0, 0, 0.6); flex-shrink: 0; }

  .pick-btn {
    display: inline-flex; align-items: center; gap: 6px;
    background: #2563eb; color: white; border: none; padding: 5px 12px;
    border-radius: 5px; font-size: 0.8rem; font-weight: 600; cursor: pointer; transition: background 0.2s;
  }
  .pick-btn:hover { background: #1d4ed8; }
  .pick-btn.active { background: #dc2626; animation: pulse 1s infinite; }

  .history-bar, .test-bar {
    display: flex; align-items: center; gap: 8px; background: #1e1e22; flex-shrink: 0;
    padding: 5px 10px; border-radius: 6px; border: 1px solid #2e2e34; margin-bottom: 8px;
  }
  .history-list { display: flex; gap: 6px; flex-wrap: wrap; }
  .history-swatch {
    width: 18px; height: 18px; border-radius: 4px; padding: 0;
    border: 1px solid rgba(255, 255, 255, 0.25); cursor: pointer; transition: transform 0.15s;
  }
  .history-swatch:hover { transform: scale(1.15); }

  .test-bar input {
    flex: 1; min-width: 0; background: #121214; color: #f4f4f5; border: 1px solid #3f3f46;
    border-radius: 4px; padding: 4px 8px; font-family: "Cascadia Code", Consolas, monospace; font-size: 0.8rem;
  }
  .set-btn {
    background: #10b981; color: #052e16; border: none; font-weight: 700;
    padding: 4px 12px; border-radius: 4px; cursor: pointer;
  }
  .set-btn:hover { background: #34d399; }

  .image-viewer {
    background: #1e1e22; border: 1px solid #2e2e34; border-radius: 8px;
    padding: 6px 10px; margin-bottom: 8px; flex-shrink: 0;
  }
  .image-bar { display: flex; justify-content: space-between; align-items: center; margin-bottom: 5px; }
  .image-viewer canvas {
    display: block; max-width: 100%; max-height: 130px; margin: 0 auto;
    border-radius: 4px; cursor: crosshair; object-fit: contain;
  }

  .picker-card {
    display: grid; grid-template-columns: 210px 1fr; gap: 12px; background: #1e1e22; flex-shrink: 0;
    padding: 10px; border-radius: 8px; border: 1px solid #2e2e34; margin-bottom: 8px;
  }

  .checkerboard {
    width: 100%; height: 74px; border-radius: 5px; overflow: hidden; border: 1px solid #3f3f46;
    background-image: linear-gradient(45deg, #2a2a2e 25%, transparent 25%),
      linear-gradient(-45deg, #2a2a2e 25%, transparent 25%),
      linear-gradient(45deg, transparent 75%, #2a2a2e 75%),
      linear-gradient(-45deg, transparent 75%, #2a2a2e 75%);
    background-size: 12px 12px; background-position: 0 0, 0 6px, 6px -6px, -6px 0;
  }
  .color-fill { width: 100%; height: 100%; }

  .controls { display: flex; flex-direction: column; gap: 5px; margin-top: 8px; font-size: 0.78rem; }
  .hex-input-row { display: flex; gap: 6px; align-items: center; margin-bottom: 3px; }
  .hex-input-row input[type="color"] { width: 30px; height: 24px; flex-shrink: 0; padding: 0; border: none; background: transparent; cursor: pointer; }
  .hex-text {
    flex: 1; min-width: 0; box-sizing: border-box; background: #121214; color: #f4f4f5; border: 1px solid #3f3f46;
    border-radius: 4px; padding: 2px 6px; font-family: "Cascadia Code", Consolas, monospace; font-size: 0.8rem;
  }
  .slider-row { display: grid; grid-template-columns: 70px 1fr; align-items: center; gap: 6px; font-size: 0.75rem; }
  .slider-row input[type="range"] { width: 100%; margin: 0; height: 13px; cursor: pointer; }
  .ch-r { color: #f87171; font-weight: 600; }
  .ch-g { color: #4ade80; font-weight: 600; }
  .ch-b { color: #60a5fa; font-weight: 600; }

  .formats-list { display: flex; flex-direction: column; gap: 4px; }
  .format-row {
    display: grid; grid-template-columns: 195px 1fr auto; align-items: center; gap: 8px;
    background: #141417; padding: 4px 4px 4px 10px; border-radius: 4px; border: 1px solid #27272a;
  }
  .label { font-size: 0.78rem; color: #a1a1aa; }
  .lang-select {
    background: transparent; color: #e4e4e7; border: none; outline: none;
    font-size: 0.78rem; padding: 0; margin-left: -3px; width: 190px; cursor: pointer;
  }
  .lang-select option { background: #1e1e22; color: #e4e4e7; }
  code { font-family: "Cascadia Code", Consolas, monospace; font-size: 0.82rem; color: #f4f4f5; }

  button {
    background: #27272a; color: #e4e4e7; border: 1px solid #3f3f46;
    padding: 3px 9px; border-radius: 4px; cursor: pointer; font-size: 0.75rem;
  }
  button:hover { background: #3f3f46; }

  .table-section {
    display: flex; flex-direction: column; flex: 1; min-height: 0;
    background: #1e1e22; padding: 10px; border-radius: 8px; border: 1px solid #2e2e34;
  }
  .table-header { display: flex; justify-content: space-between; align-items: center; gap: 10px; margin-bottom: 8px; flex-shrink: 0; }
  .table-header h2 { font-size: 0.9rem; margin: 0; }
  .table-header input {
    flex: 1; max-width: 280px; padding: 4px 8px; border-radius: 4px; font-size: 0.78rem;
    border: 1px solid #3f3f46; background: #121214; color: white;
  }

  .table-wrapper { flex: 1; min-height: 0; overflow-y: auto; border: 1px solid #27272a; border-radius: 5px; }
  .table-wrapper::-webkit-scrollbar { width: 8px; height: 8px; }
  .table-wrapper::-webkit-scrollbar-track { background: #141417; border-radius: 4px; }
  .table-wrapper::-webkit-scrollbar-thumb { background: #3f3f46; border-radius: 4px; }
  .table-wrapper::-webkit-scrollbar-thumb:hover { background: #52525b; }

  table { width: 100%; border-collapse: collapse; text-align: left; font-size: 11px; }
  th { position: sticky; top: 0; background: #18181b; padding: 5px 8px; color: #a1a1aa; border-bottom: 1px solid #27272a; z-index: 1; font-size: 11px; }
  td { padding: 3px 8px; border-bottom: 1px solid #27272a; font-size: 11px; }
  td code { font-size: 11px; }
  td button { font-size: 10.5px; padding: 2px 6px; }
  tbody tr { cursor: pointer; }
  tbody tr:hover { background: #27272a; }

  .swatch {
    display: inline-block; width: 13px; height: 13px; border-radius: 3px;
    border: 1px solid rgba(255,255,255,0.2); vertical-align: middle;
  }

  .toast {
    position: fixed; bottom: 12px; right: 12px; background: #10b981; color: #052e16;
    font-weight: 600; font-size: 0.8rem; padding: 6px 12px; border-radius: 5px;
    box-shadow: 0 4px 12px rgba(0,0,0,0.4); z-index: 100;
  }

  @keyframes pulse { 0%, 100% { opacity: 1; } 50% { opacity: 0.7; } }
</style>
