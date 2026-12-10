//! Deterministic SVG asset generator, verifier, and PNG/GIF renderer for `badbatch`.
//!
//! Usage:
//!   cargo run --locked --manifest-path tools/render_assets/Cargo.toml           # Render SVGs, PNGs, and demo.gif
//!   cargo run --locked --manifest-path tools/render_assets/Cargo.toml -- --check # Verify committed SVGs and asset presence

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

#[derive(Clone, Copy)]
struct Palette {
    bg: &'static str,
    bg_alt: &'static str,
    surface: &'static str,
    surface_alt: &'static str,
    border: &'static str,
    text: &'static str,
    muted: &'static str,
    sky: &'static str,
    sky_bg: &'static str,
    teal: &'static str,
    teal_bg: &'static str,
    teal_text: &'static str,
    amber: &'static str,
    amber_bg: &'static str,
    amber_text: &'static str,
    red: &'static str,
    red_bg: &'static str,
    red_text: &'static str,
    grid_opacity: &'static str,
}

const DARK: Palette = Palette {
    bg: "#0b101b",
    bg_alt: "#0f172a",
    surface: "#131c2e",
    surface_alt: "#0d1626",
    border: "#293548",
    text: "#f8fafc",
    muted: "#94a3b8",
    sky: "#38bdf8",
    sky_bg: "#0d2538",
    teal: "#14b8a6",
    teal_bg: "#0d2e2b",
    teal_text: "#ccfbf1",
    amber: "#f59e0b",
    amber_bg: "#33220a",
    amber_text: "#fef3c7",
    red: "#ef4444",
    red_bg: "#3b1219",
    red_text: "#fee2e2",
    grid_opacity: "0.12",
};

const LIGHT: Palette = Palette {
    bg: "#f8fafc",
    bg_alt: "#f1f5f9",
    surface: "#ffffff",
    surface_alt: "#f8fafc",
    border: "#cbd5e1",
    text: "#0f172a",
    muted: "#475569",
    sky: "#0284c7",
    sky_bg: "#e0f2fe",
    teal: "#0d9488",
    teal_bg: "#ccfbf1",
    teal_text: "#115e59",
    amber: "#d97706",
    amber_bg: "#fef3c7",
    amber_text: "#92400e",
    red: "#dc2626",
    red_bg: "#fee2e2",
    red_text: "#991b1b",
    grid_opacity: "0.18",
};

const SANS: &str = "ui-sans-serif, -apple-system, BlinkMacSystemFont, &quot;Segoe UI&quot;, Helvetica, Arial, sans-serif";
const MONO: &str =
    "ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, &quot;Liberation Mono&quot;, monospace";

struct SvgAsset {
    rel_path: &'static str,
    content: String,
}

fn render_icon_svg() -> String {
    r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" width="256" height="256" role="img" aria-label="badbatch emblem">
  <defs>
    <linearGradient id="bb-icon-bg" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#0b101b"/>
      <stop offset="100%" stop-color="#0f172a"/>
    </linearGradient>
    <linearGradient id="bb-icon-accent" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#38bdf8"/>
      <stop offset="100%" stop-color="#14b8a6"/>
    </linearGradient>
  </defs>
  <rect x="8" y="8" width="240" height="240" rx="52" fill="url(#bb-icon-bg)" stroke="#1e293b" stroke-width="4"/>
  <rect x="34" y="34" width="188" height="188" rx="34" fill="#0d1b2e" stroke="url(#bb-icon-accent)" stroke-width="3.5"/>
  <path d="M 78 128 L 126 84 L 178 84 M 78 128 L 126 128 L 178 128 M 78 128 L 126 172 L 178 172" fill="none" stroke="#475569" stroke-width="6" stroke-linecap="round" stroke-linejoin="round"/>
  <path d="M 78 128 L 126 84 L 178 84" fill="none" stroke="#14b8a6" stroke-width="6" stroke-linecap="round" stroke-linejoin="round"/>
  <path d="M 78 128 L 126 128 L 178 128" fill="none" stroke="#f59e0b" stroke-width="6" stroke-linecap="round" stroke-linejoin="round"/>
  <path d="M 78 128 L 126 172 L 178 172" fill="none" stroke="#ef4444" stroke-width="6" stroke-linecap="round" stroke-linejoin="round"/>
  <circle cx="78" cy="128" r="15" fill="#0d2538" stroke="#38bdf8" stroke-width="5"/>
  <circle cx="178" cy="84" r="12" fill="#0d2e2b" stroke="#14b8a6" stroke-width="4.5"/>
  <circle cx="178" cy="128" r="12" fill="#33220a" stroke="#f59e0b" stroke-width="4.5"/>
  <circle cx="178" cy="172" r="12" fill="#3b1219" stroke="#ef4444" stroke-width="4.5"/>
</svg>"##
        .to_string()
}

fn render_lockup_svg(p: Palette, id_suffix: &str) -> String {
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 540 96" width="540" height="96" role="img" aria-label="badbatch wordmark">
  <defs>
    <linearGradient id="bb-lk-{id_suffix}" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="{sky}"/>
      <stop offset="100%" stop-color="{teal}"/>
    </linearGradient>
  </defs>
  <rect x="8" y="8" width="80" height="80" rx="20" fill="{surface}" stroke="url(#bb-lk-{id_suffix})" stroke-width="2.5"/>
  <path d="M 28 48 L 46 31 L 68 31 M 28 48 L 68 48 M 28 48 L 46 65 L 68 65" fill="none" stroke="{border}" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>
  <path d="M 28 48 L 46 31 L 68 31" fill="none" stroke="{teal}" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>
  <path d="M 28 48 L 68 48" fill="none" stroke="{amber}" stroke-width="3" stroke-linecap="round"/>
  <path d="M 28 48 L 46 65 L 68 65" fill="none" stroke="{red}" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>
  <circle cx="28" cy="48" r="6" fill="{sky_bg}" stroke="{sky}" stroke-width="2.5"/>
  <circle cx="68" cy="31" r="5" fill="{teal_bg}" stroke="{teal}" stroke-width="2"/>
  <circle cx="68" cy="48" r="5" fill="{amber_bg}" stroke="{amber}" stroke-width="2"/>
  <circle cx="68" cy="65" r="5" fill="{red_bg}" stroke="{red}" stroke-width="2"/>

  <text x="108" y="54" font-family="{SANS}" font-size="44" font-weight="800" fill="{text}" letter-spacing="-1">badbatch</text>
  <rect x="316" y="24" width="82" height="28" rx="14" fill="{sky_bg}" stroke="{sky}" stroke-width="1.4"/>
  <text x="357" y="43" text-anchor="middle" font-family="{MONO}" font-size="14" font-weight="700" fill="{sky}">v0.2.0</text>
  <text x="110" y="79" font-family="{MONO}" font-size="12.5" font-weight="600" fill="{muted}">ARTIFACT RECALL WALKS AND COMPENSATION PLANS</text>
</svg>"##,
        id_suffix = id_suffix,
        surface = p.surface,
        border = p.border,
        text = p.text,
        muted = p.muted,
        sky = p.sky,
        sky_bg = p.sky_bg,
        teal = p.teal,
        teal_bg = p.teal_bg,
        amber = p.amber,
        amber_bg = p.amber_bg,
        red = p.red,
        red_bg = p.red_bg,
        SANS = SANS,
        MONO = MONO,
    )
}

fn render_social_card_svg() -> String {
    let p = DARK;
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1280 640" width="1280" height="640" role="img" aria-label="badbatch v0.2.0 social card">
  <defs>
    <linearGradient id="sc-bg" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="{bg}"/>
      <stop offset="55%" stop-color="{bg_alt}"/>
      <stop offset="100%" stop-color="#0b1120"/>
    </linearGradient>
    <linearGradient id="sc-accent" x1="0" y1="0" x2="1" y2="0">
      <stop offset="0%" stop-color="{sky}"/>
      <stop offset="50%" stop-color="{teal}"/>
      <stop offset="100%" stop-color="{amber}"/>
    </linearGradient>
    <pattern id="sc-grid" width="28" height="28" patternUnits="userSpaceOnUse">
      <circle cx="2" cy="2" r="1.2" fill="{muted}" fill-opacity="{grid_opacity}"/>
    </pattern>
  </defs>
  <rect x="0" y="0" width="1280" height="640" fill="url(#sc-bg)"/>
  <rect x="0" y="0" width="1280" height="640" fill="url(#sc-grid)"/>
  <rect x="28" y="28" width="1224" height="584" rx="28" fill="none" stroke="{border}" stroke-width="2"/>
  <path d="M 60 29 L 1220 29" stroke="url(#sc-accent)" stroke-width="4" stroke-linecap="round"/>

  <text x="84" y="112" font-family="{MONO}" font-size="16" font-weight="600" fill="{muted}">github.com/david-engelmann/badbatch</text>
  <text x="84" y="216" font-family="{SANS}" font-size="68" font-weight="800" fill="{text}" letter-spacing="-1.5">badbatch</text>
  <rect x="408" y="172" width="96" height="36" rx="18" fill="{sky_bg}" stroke="{sky}" stroke-width="1.5"/>
  <text x="456" y="196" text-anchor="middle" font-family="{MONO}" font-size="17" font-weight="700" fill="#7dd3fc">v0.2.0</text>

  <text x="84" y="290" font-family="{SANS}" font-size="30" font-weight="700" fill="#e2e8f0">Product recall for agent runs and artifacts</text>
  <text x="84" y="338" font-family="{SANS}" font-size="20" fill="{muted}">SHA-256 stamping, multi-start recall walks, shortest-chain</text>
  <text x="84" y="368" font-family="{SANS}" font-size="20" fill="{muted}">ownership, and offline-ranked compensation plans.</text>
  <text x="84" y="422" font-family="{MONO}" font-size="17" fill="{sky}">david-engelmann.github.io/badbatch/playground</text>

  <rect x="786" y="96" width="414" height="340" rx="20" fill="{surface}" stroke="{border}" stroke-width="1.5"/>
  <text x="816" y="136" font-family="{MONO}" font-size="13" font-weight="700" fill="{muted}">RECALL WALK · src/report.py</text>
  <rect x="816" y="160" width="354" height="48" rx="10" fill="{teal_bg}" stroke="{teal}" stroke-width="1.5"/>
  <text x="836" y="189" font-family="{MONO}" font-size="14" font-weight="700" fill="{teal_text}">build/report.html   reversible</text>
  <rect x="816" y="226" width="354" height="48" rx="10" fill="{amber_bg}" stroke="{amber}" stroke-width="1.5"/>
  <text x="836" y="255" font-family="{MONO}" font-size="14" font-weight="700" fill="{amber_text}">docs/summary.md     compensation</text>
  <rect x="816" y="292" width="354" height="48" rx="10" fill="{red_bg}" stroke="{red}" stroke-width="1.5"/>
  <text x="836" y="321" font-family="{MONO}" font-size="14" font-weight="700" fill="{red_text}">exports/report.pdf  irreversible</text>
  <text x="993" y="402" text-anchor="middle" font-family="{MONO}" font-size="13" fill="{muted}">report only · zero execution · offline</text>

  <rect x="84" y="478" width="256" height="42" rx="21" fill="{sky_bg}" stroke="{sky}" stroke-width="1.4"/>
  <text x="212" y="504" text-anchor="middle" font-family="{MONO}" font-size="15" font-weight="600" fill="#7dd3fc">cargo install badbatch</text>
  <rect x="358" y="478" width="186" height="42" rx="21" fill="{surface}" stroke="{border}" stroke-width="1.4"/>
  <text x="451" y="504" text-anchor="middle" font-family="{MONO}" font-size="15" font-weight="600" fill="#cbd5e1">badbatch mcp</text>
  <rect x="562" y="478" width="212" height="42" rx="21" fill="{surface}" stroke="{border}" stroke-width="1.4"/>
  <text x="668" y="504" text-anchor="middle" font-family="{MONO}" font-size="15" font-weight="600" fill="#cbd5e1">WASM Studio</text>
  <rect x="792" y="478" width="180" height="42" rx="21" fill="{surface}" stroke="{border}" stroke-width="1.4"/>
  <text x="882" y="504" text-anchor="middle" font-family="{MONO}" font-size="15" font-weight="600" fill="#cbd5e1">MIT License</text>
</svg>"##,
        bg = p.bg,
        bg_alt = p.bg_alt,
        surface = p.surface,
        border = p.border,
        text = p.text,
        muted = p.muted,
        sky = p.sky,
        sky_bg = p.sky_bg,
        teal = p.teal,
        teal_bg = p.teal_bg,
        teal_text = p.teal_text,
        amber = p.amber,
        amber_bg = p.amber_bg,
        amber_text = p.amber_text,
        red = p.red,
        red_bg = p.red_bg,
        red_text = p.red_text,
        grid_opacity = p.grid_opacity,
        SANS = SANS,
        MONO = MONO,
    )
}

fn render_hero_svg(p: Palette, id_suffix: &str) -> String {
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 360" width="1200" height="360" role="img" aria-label="badbatch provenance walk and terminal preview">
  <defs>
    <linearGradient id="hero-bg-{id_suffix}" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="{bg}"/>
      <stop offset="100%" stop-color="{bg_alt}"/>
    </linearGradient>
    <linearGradient id="hero-bar-{id_suffix}" x1="0" y1="0" x2="1" y2="0">
      <stop offset="0%" stop-color="{sky}"/>
      <stop offset="50%" stop-color="{teal}"/>
      <stop offset="100%" stop-color="{red}"/>
    </linearGradient>
    <pattern id="hero-grid-{id_suffix}" width="24" height="24" patternUnits="userSpaceOnUse">
      <circle cx="2" cy="2" r="1.1" fill="{muted}" fill-opacity="{grid_opacity}"/>
    </pattern>
  </defs>
  <rect x="0" y="0" width="1200" height="360" rx="18" fill="url(#hero-bg-{id_suffix})" stroke="{border}" stroke-width="1.5"/>
  <rect x="0" y="0" width="1200" height="360" rx="18" fill="url(#hero-grid-{id_suffix})"/>
  <path d="M 32 1.5 L 1168 1.5" stroke="url(#hero-bar-{id_suffix})" stroke-width="3.5" stroke-linecap="round"/>

  <!-- Left panel: Provenance Recall DAG -->
  <rect x="20" y="20" width="574" height="320" rx="14" fill="{surface}" stroke="{border}" stroke-width="1.2"/>
  <text x="38" y="46" font-family="{MONO}" font-size="11.5" font-weight="700" fill="{sky}">BLAST-RADIUS DERIVATION DAG (SESSION run-0013)</text>

  <!-- Edges -->
  <path d="M 188 104 C 200 104, 200 92, 212 92" fill="none" stroke="{sky}" stroke-width="2.4"/>
  <path d="M 188 220 C 200 220, 200 202, 212 202" fill="none" stroke="{muted}" stroke-width="1.8" stroke-dasharray="4 3"/>
  <path d="M 188 220 C 200 220, 200 266, 212 266" fill="none" stroke="{muted}" stroke-width="1.8" stroke-dasharray="4 3"/>
  <path d="M 388 92 L 412 92" fill="none" stroke="{amber}" stroke-width="2.2"/>
  <path d="M 495 118 L 495 142" fill="none" stroke="{red}" stroke-width="2.2"/>

  <!-- Start nodes -->
  <rect x="38" y="78" width="150" height="52" rx="9" fill="{sky_bg}" stroke="{sky}" stroke-width="2"/>
  <text x="50" y="100" font-family="{MONO}" font-size="12" font-weight="700" fill="{text}">src/report.py</text>
  <text x="50" y="118" font-family="{MONO}" font-size="10" fill="{sky}">start · created</text>

  <rect x="38" y="194" width="150" height="52" rx="9" fill="{surface_alt}" stroke="{border}" stroke-width="1.5"/>
  <text x="50" y="216" font-family="{MONO}" font-size="12" font-weight="700" fill="{text}">src/data.csv</text>
  <text x="50" y="234" font-family="{MONO}" font-size="10" fill="{muted}">start · modified</text>

  <!-- Column 2 artifacts -->
  <rect x="212" y="66" width="176" height="52" rx="9" fill="{teal_bg}" stroke="{teal}" stroke-width="1.8"/>
  <text x="224" y="88" font-family="{MONO}" font-size="11.5" font-weight="700" fill="{teal_text}">build/report.html</text>
  <text x="224" y="106" font-family="{MONO}" font-size="10" fill="{teal_text}">reversible · current</text>

  <rect x="212" y="176" width="176" height="52" rx="9" fill="{teal_bg}" stroke="{teal}" stroke-width="1.5"/>
  <text x="224" y="198" font-family="{MONO}" font-size="11.5" font-weight="700" fill="{teal_text}">build/chart.png</text>
  <text x="224" y="216" font-family="{MONO}" font-size="10" fill="{amber}">reversible · drifted</text>

  <rect x="212" y="240" width="176" height="52" rx="9" fill="{red_bg}" stroke="{red}" stroke-width="1.5"/>
  <text x="224" y="262" font-family="{MONO}" font-size="11.5" font-weight="700" fill="{red_text}">dist/bundle.zip</text>
  <text x="224" y="280" font-family="{MONO}" font-size="10" fill="{red_text}">irreversible · current</text>

  <!-- Column 3 chain -->
  <rect x="412" y="66" width="166" height="52" rx="9" fill="{amber_bg}" stroke="{amber}" stroke-width="1.8"/>
  <text x="424" y="88" font-family="{MONO}" font-size="11.5" font-weight="700" fill="{amber_text}">docs/summary.md</text>
  <text x="424" y="106" font-family="{MONO}" font-size="10" fill="{amber_text}">comp-req · missing</text>

  <rect x="412" y="142" width="166" height="52" rx="9" fill="{red_bg}" stroke="{red}" stroke-width="1.8"/>
  <text x="424" y="164" font-family="{MONO}" font-size="11.5" font-weight="700" fill="{red_text}">exports/report.pdf</text>
  <text x="424" y="182" font-family="{MONO}" font-size="10" fill="{red_text}">irreversible · current</text>

  <text x="38" y="324" font-family="{MONO}" font-size="11" fill="{muted}">Sorted by reversibility class · earliest start owns shared paths</text>

  <!-- Right panel: Terminal output -->
  <rect x="610" y="20" width="570" height="320" rx="14" fill="#0d1322" stroke="{border}" stroke-width="1.2"/>
  <circle cx="634" cy="43" r="5" fill="#ef4444"/>
  <circle cx="652" cy="43" r="5" fill="#f59e0b"/>
  <circle cx="670" cy="43" r="5" fill="#14b8a6"/>
  <text x="692" y="47" font-family="{MONO}" font-size="11.5" fill="#94a3b8">badbatch recall &amp;&amp; badbatch plan (live CLI)</text>

  <text x="628" y="76" font-family="{MONO}" font-size="11" font-weight="700" fill="#38bdf8">$ badbatch recall examples/stamp.txt examples/current-state.txt src/report.py</text>
  <text x="628" y="96" font-family="{MONO}" font-size="11" fill="#e2e8f0">recall src/report.py</text>
  <text x="628" y="114" font-family="{MONO}" font-size="10.8" fill="#5eead4">artifact build/report.html reversible current</text>
  <text x="644" y="130" font-family="{MONO}" font-size="10.5" fill="#94a3b8">chain src/report.py -&gt; build/report.html</text>
  <text x="628" y="148" font-family="{MONO}" font-size="10.8" fill="#fcd34d">artifact docs/summary.md reversible-with-compensation missing</text>
  <text x="644" y="164" font-family="{MONO}" font-size="10.5" fill="#94a3b8">chain src/report.py -&gt; build/report.html -&gt; docs/summary.md</text>
  <text x="628" y="182" font-family="{MONO}" font-size="10.8" fill="#fca5a5">artifact exports/report.pdf irreversible current</text>
  <text x="644" y="198" font-family="{MONO}" font-size="10.5" fill="#94a3b8">chain src/report.py -&gt; build/report.html -&gt; docs/summary.md -&gt; exports/report.pdf</text>

  <text x="628" y="224" font-family="{MONO}" font-size="11" font-weight="700" fill="#38bdf8">$ badbatch plan examples/stamp.txt examples/current-state.txt src/report.py</text>
  <text x="628" y="242" font-family="{MONO}" font-size="10.8" fill="#94a3b8">compensation rebuild-from-parents   |   compensation remove-artifact</text>
  <text x="628" y="260" font-family="{MONO}" font-size="10.8" fill="#fcd34d">compensation none required, the artifact is already absent</text>
  <text x="628" y="278" font-family="{MONO}" font-size="10.8" fill="#fca5a5">compensation quarantine-artifact</text>

  <rect x="628" y="296" width="534" height="28" rx="7" fill="#131c2e"/>
  <text x="642" y="314" font-family="{MONO}" font-size="11" fill="#7dd3fc">Read-only · Zero network · Deterministic JSON · MCP stdio · WASM Studio</text>
</svg>"##,
        id_suffix = id_suffix,
        bg = p.bg,
        bg_alt = p.bg_alt,
        surface = p.surface,
        surface_alt = p.surface_alt,
        border = p.border,
        text = p.text,
        muted = p.muted,
        sky = p.sky,
        sky_bg = p.sky_bg,
        teal = p.teal,
        teal_bg = p.teal_bg,
        teal_text = p.teal_text,
        amber = p.amber,
        amber_bg = p.amber_bg,
        amber_text = p.amber_text,
        red = p.red,
        red_bg = p.red_bg,
        red_text = p.red_text,
        grid_opacity = p.grid_opacity,
        MONO = MONO,
    )
}

fn render_how_it_works_svg(p: Palette, id_suffix: &str) -> String {
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1080 280" width="1080" height="280" role="img" aria-label="badbatch 4-stage pipeline">
  <rect x="0" y="0" width="1080" height="280" rx="16" fill="{bg}" stroke="{border}" stroke-width="1.5"/>
  <text x="32" y="42" font-family="{MONO}" font-size="13" font-weight="700" fill="{sky}">HOW BADBATCH WORKS · DETERMINISTIC FOUR-STAGE PIPELINE ({id_suffix})</text>

  <!-- Stage 1 -->
  <rect x="32" y="68" width="226" height="178" rx="12" fill="{surface}" stroke="{sky}" stroke-width="1.8"/>
  <text x="50" y="96" font-family="{MONO}" font-size="12" font-weight="700" fill="{sky}">01 · STAMP</text>
  <text x="50" y="124" font-family="{SANS}" font-size="18" font-weight="700" fill="{text}">Normalize Run Record</text>
  <text x="50" y="152" font-family="{SANS}" font-size="13" fill="{muted}">Hashes file and artifact bodies</text>
  <text x="50" y="172" font-family="{SANS}" font-size="13" fill="{muted}">with SHA-256, sorts entries, and</text>
  <text x="50" y="192" font-family="{SANS}" font-size="13" fill="{muted}">refuses cycles iteratively.</text>
  <text x="50" y="226" font-family="{MONO}" font-size="11.5" fill="{sky}">badbatch stamp record.txt</text>

  <path d="M 262 157 L 288 157" fill="none" stroke="{sky}" stroke-width="2.5" stroke-linecap="round"/>

  <!-- Stage 2 -->
  <rect x="292" y="68" width="226" height="178" rx="12" fill="{surface}" stroke="{teal}" stroke-width="1.8"/>
  <text x="310" y="96" font-family="{MONO}" font-size="12" font-weight="700" fill="{teal}">02 · RECALL</text>
  <text x="310" y="124" font-family="{SANS}" font-size="18" font-weight="700" fill="{text}">Walk Blast Radius</text>
  <text x="310" y="152" font-family="{SANS}" font-size="13" fill="{muted}">BFS union from one or more</text>
  <text x="310" y="172" font-family="{SANS}" font-size="13" fill="{muted}">starts, shortest chain, status</text>
  <text x="310" y="192" font-family="{SANS}" font-size="13" fill="{muted}">current, drifted, or missing.</text>
  <text x="310" y="226" font-family="{MONO}" font-size="11.5" fill="{teal}">badbatch recall &lt;args&gt;</text>

  <path d="M 522 157 L 548 157" fill="none" stroke="{teal}" stroke-width="2.5" stroke-linecap="round"/>

  <!-- Stage 3 -->
  <rect x="552" y="68" width="226" height="178" rx="12" fill="{surface}" stroke="{amber}" stroke-width="1.8"/>
  <text x="570" y="96" font-family="{MONO}" font-size="12" font-weight="700" fill="{amber}">03 · PLAN</text>
  <text x="570" y="124" font-family="{SANS}" font-size="18" font-weight="700" fill="{text}">Rank Compensations</text>
  <text x="570" y="152" font-family="{SANS}" font-size="13" fill="{muted}">Proposes rebuild, remove, or</text>
  <text x="570" y="172" font-family="{SANS}" font-size="13" fill="{muted}">quarantine per class and status</text>
  <text x="570" y="192" font-family="{SANS}" font-size="13" fill="{muted}">for human sign-off. Zero exec.</text>
  <text x="570" y="226" font-family="{MONO}" font-size="11.5" fill="{amber}">badbatch plan &lt;args&gt;</text>

  <path d="M 782 157 L 808 157" fill="none" stroke="{amber}" stroke-width="2.5" stroke-linecap="round"/>

  <!-- Stage 4 -->
  <rect x="812" y="68" width="236" height="178" rx="12" fill="{surface}" stroke="{red}" stroke-width="1.8"/>
  <text x="830" y="96" font-family="{MONO}" font-size="12" font-weight="700" fill="{red}">04 · GRAPH AND MCP</text>
  <text x="830" y="124" font-family="{SANS}" font-size="18" font-weight="700" fill="{text}">Inspect Everywhere</text>
  <text x="830" y="152" font-family="{SANS}" font-size="13" fill="{muted}">Emit Mermaid, DOT, JSON DAGs</text>
  <text x="830" y="172" font-family="{SANS}" font-size="13" fill="{muted}">or serve five read-only MCP</text>
  <text x="830" y="192" font-family="{SANS}" font-size="13" fill="{muted}">tools over newline stdio JSON.</text>
  <text x="830" y="226" font-family="{MONO}" font-size="11.5" fill="{red}">badbatch graph / mcp</text>
</svg>"##,
        id_suffix = id_suffix,
        bg = p.bg,
        surface = p.surface,
        border = p.border,
        text = p.text,
        muted = p.muted,
        sky = p.sky,
        teal = p.teal,
        amber = p.amber,
        red = p.red,
        SANS = SANS,
        MONO = MONO,
    )
}

fn render_judgment_seam_svg(p: Palette, id_suffix: &str) -> String {
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1080 280" width="1080" height="280" role="img" aria-label="badbatch fail-closed judgment seam">
  <rect x="0" y="0" width="1080" height="280" rx="16" fill="{bg}" stroke="{border}" stroke-width="1.5"/>
  <text x="32" y="42" font-family="{MONO}" font-size="13" font-weight="700" fill="{amber}">THE JUDGMENT SEAM · FAIL-CLOSED OFFLINE FIXTURE CONTRACT ({id_suffix})</text>

  <rect x="32" y="68" width="318" height="180" rx="12" fill="{surface}" stroke="{border}" stroke-width="1.5"/>
  <text x="52" y="98" font-family="{MONO}" font-size="12" font-weight="700" fill="{sky}">REQUEST TO FIXTURE PLAYER</text>
  <text x="52" y="128" font-family="{SANS}" font-size="17" font-weight="700" fill="{text}">Two Bounded Judgment Points</text>
  <text x="52" y="156" font-family="{MONO}" font-size="12" fill="{muted}">1. classification (unclassed)</text>
  <text x="52" y="178" font-family="{MONO}" font-size="12" fill="{muted}">2. compensation-ranking</text>
  <text x="52" y="206" font-family="{SANS}" font-size="12.5" fill="{muted}">Recorded files validated strictly by</text>
  <text x="52" y="226" font-family="{SANS}" font-size="12.5" fill="{muted}">canonical JSON key and numeric checks.</text>

  <path d="M 356 126 L 396 126 M 356 196 L 396 196" fill="none" stroke="{muted}" stroke-width="2" stroke-linecap="round"/>

  <rect x="402" y="68" width="314" height="82" rx="12" fill="{teal_bg}" stroke="{teal}" stroke-width="1.8"/>
  <text x="422" y="96" font-family="{MONO}" font-size="12" font-weight="700" fill="{teal}">CONFIDENCE &gt;= 0.60</text>
  <text x="422" y="120" font-family="{SANS}" font-size="15.5" font-weight="700" fill="{teal_text}">Trusted Proposal or Score</text>
  <text x="422" y="139" font-family="{MONO}" font-size="11.5" fill="{teal_text}">prints "(proposed)" or "score X.XX"</text>

  <rect x="402" y="166" width="314" height="82" rx="12" fill="{red_bg}" stroke="{red}" stroke-width="1.8"/>
  <text x="422" y="194" font-family="{MONO}" font-size="12" font-weight="700" fill="{red}">ABSTAIN · CONF &lt; 0.60 · BAD SHAPE</text>
  <text x="422" y="218" font-family="{SANS}" font-size="15.5" font-weight="700" fill="{red_text}">Fail-Closed Refusal (Exit 2)</text>
  <text x="422" y="237" font-family="{MONO}" font-size="11.5" fill="{red_text}">refuses unclassed walk before output</text>

  <path d="M 722 158 L 760 158" fill="none" stroke="{sky}" stroke-width="2.5" stroke-linecap="round"/>

  <rect x="766" y="68" width="282" height="180" rx="12" fill="{surface}" stroke="{sky}" stroke-width="1.8"/>
  <text x="786" y="98" font-family="{MONO}" font-size="12" font-weight="700" fill="{sky}">NEVER MUTATES INPUTS</text>
  <text x="786" y="128" font-family="{SANS}" font-size="17" font-weight="700" fill="{text}">Provenance Stays Pure</text>
  <text x="786" y="158" font-family="{SANS}" font-size="13" fill="{muted}">Proposed classes and scores never</text>
  <text x="786" y="178" font-family="{SANS}" font-size="13" fill="{muted}">write back into stamp files.</text>
  <text x="786" y="204" font-family="{SANS}" font-size="13" fill="{muted}">Offline, replayable, zero live LLM</text>
  <text x="786" y="224" font-family="{SANS}" font-size="13" fill="{muted}">calls during recall or planning.</text>
</svg>"##,
        id_suffix = id_suffix,
        bg = p.bg,
        surface = p.surface,
        border = p.border,
        text = p.text,
        muted = p.muted,
        sky = p.sky,
        teal = p.teal,
        teal_bg = p.teal_bg,
        teal_text = p.teal_text,
        amber = p.amber,
        red = p.red,
        red_bg = p.red_bg,
        red_text = p.red_text,
        SANS = SANS,
        MONO = MONO,
    )
}

fn render_runrecord_stack_svg(p: Palette, id_suffix: &str) -> String {
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1080 260" width="1080" height="260" role="img" aria-label="badbatch boundary between run recording and recall execution">
  <rect x="0" y="0" width="1080" height="260" rx="16" fill="{bg}" stroke="{border}" stroke-width="1.5"/>
  <text x="32" y="42" font-family="{MONO}" font-size="13" font-weight="700" fill="{teal}">CLEAR ARCHITECTURAL BOUNDARY · RECORD VS STAMP VS EXECUTE ({id_suffix})</text>

  <rect x="32" y="68" width="308" height="162" rx="12" fill="{surface}" stroke="{border}" stroke-width="1.5"/>
  <text x="52" y="96" font-family="{MONO}" font-size="12" font-weight="700" fill="{muted}">UPSTREAM · FLIGHTTAPE</text>
  <text x="52" y="124" font-family="{SANS}" font-size="18" font-weight="700" fill="{text}">Records Live Agent Runs</text>
  <text x="52" y="152" font-family="{SANS}" font-size="13" fill="{muted}">Captures run ID, agent, prompt hash,</text>
  <text x="52" y="172" font-family="{SANS}" font-size="13" fill="{muted}">touched files, and derived artifacts</text>
  <text x="52" y="192" font-family="{SANS}" font-size="13" fill="{muted}">into a plain run-record stream.</text>
  <text x="52" y="216" font-family="{MONO}" font-size="11.5" fill="{muted}">run-record.txt</text>

  <path d="M 346 149 L 382 149" fill="none" stroke="{sky}" stroke-width="2.8" stroke-linecap="round"/>

  <rect x="386" y="64" width="322" height="170" rx="12" fill="{sky_bg}" stroke="{sky}" stroke-width="2.2"/>
  <text x="406" y="94" font-family="{MONO}" font-size="12" font-weight="700" fill="{sky}">THIS CRATE · BADBATCH</text>
  <text x="406" y="122" font-family="{SANS}" font-size="18" font-weight="700" fill="{text}">Stamps, Walks, and Plans</text>
  <text x="406" y="150" font-family="{SANS}" font-size="13" fill="{text}">Pure read-only analysis of what runs</text>
  <text x="406" y="170" font-family="{SANS}" font-size="13" fill="{text}">left behind. Computes blast radius and</text>
  <text x="406" y="190" font-family="{SANS}" font-size="13" fill="{text}">ranked compensations per artifact.</text>
  <text x="406" y="218" font-family="{MONO}" font-size="11.5" fill="{sky}">stamp · recall · plan · validate · graph</text>

  <path d="M 714 149 L 750 149" fill="none" stroke="{amber}" stroke-width="2.8" stroke-linecap="round"/>

  <rect x="754" y="68" width="294" height="162" rx="12" fill="{surface}" stroke="{amber}" stroke-width="1.6"/>
  <text x="774" y="96" font-family="{MONO}" font-size="12" font-weight="700" fill="{amber}">DOWNSTREAM · HUMAN / CI</text>
  <text x="774" y="124" font-family="{SANS}" font-size="18" font-weight="700" fill="{text}">Approves and Remediates</text>
  <text x="774" y="152" font-family="{SANS}" font-size="13" fill="{muted}">Reviews quarantined outputs and</text>
  <text x="774" y="172" font-family="{SANS}" font-size="13" fill="{muted}">irreversible dependencies before</text>
  <text x="774" y="192" font-family="{SANS}" font-size="13" fill="{muted}">touching any production filesystem.</text>
  <text x="774" y="216" font-family="{MONO}" font-size="11.5" fill="{amber}">plan.txt / mcp / ci gate</text>
</svg>"##,
        id_suffix = id_suffix,
        bg = p.bg,
        surface = p.surface,
        border = p.border,
        text = p.text,
        muted = p.muted,
        sky = p.sky,
        sky_bg = p.sky_bg,
        teal = p.teal,
        amber = p.amber,
        SANS = SANS,
        MONO = MONO,
    )
}

fn generate_svgs() -> Vec<SvgAsset> {
    vec![
        SvgAsset {
            rel_path: "docs/media/icon.svg",
            content: render_icon_svg(),
        },
        SvgAsset {
            rel_path: "docs/media/badbatch-lockup-dark.svg",
            content: render_lockup_svg(DARK, "dark"),
        },
        SvgAsset {
            rel_path: "docs/media/badbatch-lockup-light.svg",
            content: render_lockup_svg(LIGHT, "light"),
        },
        SvgAsset {
            rel_path: "docs/assets/social-card.svg",
            content: render_social_card_svg(),
        },
        SvgAsset {
            rel_path: "docs/assets/hero.svg",
            content: render_hero_svg(DARK, "default"),
        },
        SvgAsset {
            rel_path: "docs/assets/hero-dark.svg",
            content: render_hero_svg(DARK, "dark"),
        },
        SvgAsset {
            rel_path: "docs/assets/hero-light.svg",
            content: render_hero_svg(LIGHT, "light"),
        },
        SvgAsset {
            rel_path: "docs/media/how-it-works-dark.svg",
            content: render_how_it_works_svg(DARK, "dark"),
        },
        SvgAsset {
            rel_path: "docs/media/how-it-works-light.svg",
            content: render_how_it_works_svg(LIGHT, "light"),
        },
        SvgAsset {
            rel_path: "docs/media/judgment-seam-dark.svg",
            content: render_judgment_seam_svg(DARK, "dark"),
        },
        SvgAsset {
            rel_path: "docs/media/judgment-seam-light.svg",
            content: render_judgment_seam_svg(LIGHT, "light"),
        },
        SvgAsset {
            rel_path: "docs/media/runrecord-stack-dark.svg",
            content: render_runrecord_stack_svg(DARK, "dark"),
        },
        SvgAsset {
            rel_path: "docs/media/runrecord-stack-light.svg",
            content: render_runrecord_stack_svg(LIGHT, "light"),
        },
    ]
}

fn repo_root() -> PathBuf {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest_dir
        .parent()
        .and_then(|p| p.parent())
        .expect("tools/render_assets sits two levels below repo root")
        .to_path_buf()
}

fn chrome_path() -> PathBuf {
    for candidate in [
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
        "google-chrome",
        "chromium",
    ] {
        let p = Path::new(candidate);
        if p.exists() {
            return p.to_path_buf();
        }
    }
    PathBuf::from("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome")
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn highlight_terminal_line(line: &str) -> String {
    let esc = html_escape(line);
    if line.starts_with("$ ") {
        return format!(r#"<span class="cmd">{esc}</span>"#);
    }
    if line.starts_with("error") {
        return format!(r#"<span class="err">{esc}</span>"#);
    }
    if line.starts_with("compensation ") {
        if line.contains("none required") {
            return format!(r#"<span class="amber">{esc}</span>"#);
        }
        return format!(r#"<span class="dim">{esc}</span>"#);
    }
    if line.contains(" irreversible ") {
        return format!(r#"<span class="red">{esc}</span>"#);
    }
    if line.contains(" reversible-with-compensation ") {
        return format!(r#"<span class="amber">{esc}</span>"#);
    }
    if line.contains(" reversible ") {
        return format!(r#"<span class="teal">{esc}</span>"#);
    }
    if line.starts_with("stamp ")
        || line.starts_with("recall ")
        || line.starts_with("plan ")
        || line.starts_with("flowchart ")
        || line.starts_with("valid ")
    {
        return format!(r#"<span class="sky">{esc}</span>"#);
    }
    esc
}

fn build_terminal_frame_html(
    step_badge: &str,
    title: &str,
    command: &str,
    output: &str,
    footer: &str,
) -> String {
    let mut body_lines = vec![highlight_terminal_line(&format!("$ {command}"))];
    for line in output.lines().take(15) {
        body_lines.push(highlight_terminal_line(line));
    }
    let body = body_lines.join("\n");
    format!(
        r##"<!doctype html>
<html>
<head>
<meta charset="utf-8"/>
<style>
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  body {{
    width: 1120px; height: 620px;
    background: linear-gradient(135deg, #0b101b 0%, #0f172a 100%);
    font-family: ui-sans-serif, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
    display: flex; align-items: center; justify-content: center; padding: 28px;
    color: #e2e8f0;
  }}
  .win {{
    width: 100%; height: 100%;
    background: #0d1322; border: 1.5px solid #293548; border-radius: 16px;
    display: flex; flex-direction: column; overflow: hidden;
    box-shadow: 0 24px 60px rgba(0,0,0,0.45);
  }}
  .bar {{
    height: 46px; background: #131c2e; border-bottom: 1px solid #243247;
    display: flex; align-items: center; justify-content: space-between; padding: 0 18px;
  }}
  .dots {{ display: flex; gap: 8px; align-items: center; }}
  .dot {{ width: 12px; height: 12px; border-radius: 50%; }}
  .r {{ background: #ef4444; }} .y {{ background: #f59e0b; }} .g {{ background: #14b8a6; }}
  .title {{ font-size: 13px; color: #94a3b8; font-weight: 600; }}
  .badge {{
    font-family: ui-monospace, monospace; font-size: 12px; font-weight: 700;
    color: #38bdf8; background: #0d2538; border: 1px solid #38bdf8;
    padding: 3px 10px; border-radius: 999px;
  }}
  pre {{
    flex: 1; padding: 22px 26px; overflow: hidden;
    font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
    font-size: 15px; line-height: 1.58; white-space: pre-wrap; word-break: break-word;
  }}
  .cmd {{ color: #38bdf8; font-weight: 700; }}
  .sky {{ color: #7dd3fc; font-weight: 700; }}
  .teal {{ color: #5eead4; }}
  .amber {{ color: #fcd34d; }}
  .red {{ color: #fca5a5; }}
  .err {{ color: #f87171; font-weight: 700; }}
  .dim {{ color: #94a3b8; }}
  .foot {{
    height: 40px; background: #101829; border-top: 1px solid #243247;
    display: flex; align-items: center; justify-content: space-between;
    padding: 0 22px; font-family: ui-monospace, monospace; font-size: 12.5px; color: #94a3b8;
  }}
  .foot strong {{ color: #14b8a6; }}
</style>
</head>
<body>
  <div class="win">
    <div class="bar">
      <div class="dots">
        <span class="dot r"></span><span class="dot y"></span><span class="dot g"></span>
        <span class="title" style="margin-left:10px;">{title}</span>
      </div>
      <span class="badge">{step_badge}</span>
    </div>
    <pre>{body}</pre>
    <div class="foot">
      <span><strong>badbatch v0.2.0</strong> · live binary capture</span>
      <span>{footer}</span>
    </div>
  </div>
</body>
</html>"##,
        title = html_escape(title),
        step_badge = html_escape(step_badge),
        body = body,
        footer = html_escape(footer),
    )
}

fn find_badbatch_binary(root: &Path) -> Option<PathBuf> {
    for rel in ["target/release/badbatch", "target/debug/badbatch"] {
        let p = root.join(rel);
        if p.exists() {
            return Some(p);
        }
    }
    None
}

fn run_badbatch(bin: &Path, root: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new(bin)
        .current_dir(root)
        .args(args)
        .output()
        .map_err(|e| format!("failed to run {}: {e}", bin.display()))?;
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    if stdout.trim().is_empty() && !stderr.trim().is_empty() {
        Ok(stderr.trim_end().to_string())
    } else {
        Ok(stdout.trim_end().to_string())
    }
}

fn screenshot_url(
    chrome: &Path,
    profile_dir: &Path,
    url: &str,
    out_png: &Path,
    width: u32,
    height: u32,
    transparent: bool,
) -> Result<(), String> {
    let mut cmd = Command::new(chrome);
    cmd.args([
        "--headless=new",
        "--disable-gpu",
        "--hide-scrollbars",
        "--no-first-run",
        &format!("--user-data-dir={}", profile_dir.display()),
        &format!("--window-size={width},{height}"),
        &format!("--screenshot={}", out_png.display()),
    ]);
    if transparent {
        cmd.arg("--default-background-color=00000000");
    }
    cmd.arg(url);
    let status = cmd
        .status()
        .map_err(|e| format!("failed to run headless Chrome: {e}"))?;
    if !status.success() {
        return Err(format!("headless Chrome failed for {url}"));
    }
    Ok(())
}

fn render_rasters(root: &Path) -> Result<(), String> {
    let chrome = chrome_path();
    if !chrome.exists() {
        return Err(format!("Chrome not found at {}", chrome.display()));
    }
    let bin = find_badbatch_binary(root)
        .ok_or_else(|| "built badbatch binary not found in target/debug or target/release; run cargo build first".to_string())?;

    let work_dir = root.join("tools/render_assets/target/frames");
    let profile_dir = root.join("tools/render_assets/target/chrome-profile");
    fs::create_dir_all(&work_dir).map_err(|e| e.to_string())?;
    fs::create_dir_all(&profile_dir).map_err(|e| e.to_string())?;

    let icon_svg = root.join("docs/media/icon.svg");
    let icon_png = root.join("docs/media/icon.png");
    screenshot_url(
        &chrome,
        &profile_dir,
        &format!("file://{}", icon_svg.display()),
        &icon_png,
        256,
        256,
        true,
    )?;

    let sc_svg = root.join("docs/assets/social-card.svg");
    let sc_png = root.join("docs/assets/social-card.png");
    screenshot_url(
        &chrome,
        &profile_dir,
        &format!("file://{}", sc_svg.display()),
        &sc_png,
        1280,
        640,
        false,
    )?;
    fs::copy(&sc_png, root.join("docs/media/social-card-dark.png"))
        .map_err(|e| format!("failed copying social-card-dark.png: {e}"))?;

    for (svg_rel, png_name, w, h) in [
        (
            "docs/media/badbatch-lockup-dark.svg",
            "preview-lockup-dark.png",
            540u32,
            96u32,
        ),
        (
            "docs/assets/hero-dark.svg",
            "preview-hero-dark.png",
            1200,
            360,
        ),
        (
            "docs/media/how-it-works-dark.svg",
            "preview-how-it-works-dark.png",
            1080,
            280,
        ),
        (
            "docs/media/judgment-seam-dark.svg",
            "preview-judgment-seam-dark.png",
            1080,
            280,
        ),
        (
            "docs/media/runrecord-stack-dark.svg",
            "preview-runrecord-stack-dark.png",
            1080,
            260,
        ),
    ] {
        screenshot_url(
            &chrome,
            &profile_dir,
            &format!("file://{}", root.join(svg_rel).display()),
            &work_dir.join(png_name),
            w,
            h,
            false,
        )?;
    }

    let scenes: [(&str, &str, &[&str], &str); 5] = [
        (
            "STEP 1 OF 5 · VALIDATE",
            "badbatch validate · run record syntax check",
            &["validate", "record", "examples/run-record.txt", "--json"],
            "validates format and derivation DAG before stamping",
        ),
        (
            "STEP 2 OF 5 · STAMP",
            "badbatch stamp · SHA-256 provenance manifest",
            &["stamp", "examples/run-record.txt"],
            "hashes touched files and derived artifacts offline",
        ),
        (
            "STEP 3 OF 5 · RECALL",
            "badbatch recall · blast radius from poisoned src/report.py",
            &[
                "recall",
                "examples/stamp.txt",
                "examples/current-state.txt",
                "src/report.py",
            ],
            "sorts downstream outputs reversible -> compensation -> irreversible",
        ),
        (
            "STEP 4 OF 5 · PLAN",
            "badbatch plan · human review compensation table",
            &[
                "plan",
                "examples/stamp.txt",
                "examples/current-state.txt",
                "src/report.py",
            ],
            "report-only candidate actions with zero filesystem writes",
        ),
        (
            "STEP 5 OF 5 · GRAPH + REFUSE",
            "badbatch graph --format mermaid · blast-radius diagram",
            &[
                "graph",
                "--format",
                "mermaid",
                "examples/stamp.txt",
                "examples/current-state.txt",
                "src/report.py",
                "src/data.csv",
            ],
            "earliest start owns shared paths · zero execution",
        ),
    ];

    for (idx, (badge, title, args, footer)) in scenes.iter().enumerate() {
        let output = run_badbatch(&bin, root, args)?;
        let cmd_str = format!("badbatch {}", args.join(" "));
        let html = build_terminal_frame_html(badge, title, &cmd_str, &output, footer);
        let html_path = work_dir.join(format!("frame_{idx:02}.html"));
        let png_path = work_dir.join(format!("frame_{idx:02}.png"));
        fs::write(&html_path, html).map_err(|e| e.to_string())?;
        screenshot_url(
            &chrome,
            &profile_dir,
            &format!("file://{}", html_path.display()),
            &png_path,
            1120,
            620,
            false,
        )?;
    }

    fs::copy(
        work_dir.join("frame_02.png"),
        root.join("docs/media/demo-poster.png"),
    )
    .map_err(|e| format!("failed writing demo-poster.png: {e}"))?;

    let palette_path = work_dir.join("palette.png");
    let demo_gif = root.join("docs/media/demo.gif");
    let pal_status = Command::new("ffmpeg")
        .args([
            "-y",
            "-framerate",
            "0.45",
            "-i",
            &work_dir.join("frame_%02d.png").to_string_lossy(),
            "-vf",
            "scale=960:-1:flags=lanczos,palettegen=stats_mode=diff",
            &palette_path.to_string_lossy(),
        ])
        .status()
        .map_err(|e| format!("failed to run ffmpeg palettegen: {e}"))?;
    if !pal_status.success() {
        return Err("ffmpeg palettegen failed".to_string());
    }
    let gif_status = Command::new("ffmpeg")
        .args([
            "-y",
            "-framerate",
            "0.45",
            "-i",
            &work_dir.join("frame_%02d.png").to_string_lossy(),
            "-i",
            &palette_path.to_string_lossy(),
            "-lavfi",
            "scale=960:-1:flags=lanczos [x]; [x][1:v] paletteuse=dither=bayer:bayer_scale=3",
            "-loop",
            "0",
            &demo_gif.to_string_lossy(),
        ])
        .status()
        .map_err(|e| format!("failed to run ffmpeg paletteuse: {e}"))?;
    if !gif_status.success() {
        return Err("ffmpeg gif encode failed".to_string());
    }

    let size = fs::metadata(&demo_gif).map_err(|e| e.to_string())?.len();
    if size > 2_500_000 {
        return Err(format!("demo.gif exceeded 2.5 MB ({size} bytes)"));
    }
    println!(
        "Rendered PNGs and demo.gif ({:.1} KiB) successfully.",
        size as f64 / 1024.0
    );
    Ok(())
}

fn check_assets(root: &Path, svgs: &[SvgAsset]) -> Result<(), String> {
    for asset in svgs {
        let p = root.join(asset.rel_path);
        let on_disk = fs::read_to_string(&p)
            .map_err(|e| format!("missing generated asset {}: {e}", asset.rel_path))?;
        if on_disk != asset.content {
            return Err(format!(
                "generated asset {} differs from tools/render_assets output",
                asset.rel_path
            ));
        }
    }
    for rel in [
        "docs/assets/social-card.png",
        "docs/media/social-card-dark.png",
        "docs/media/icon.png",
        "docs/media/demo-poster.png",
        "docs/media/demo.gif",
    ] {
        let meta =
            fs::metadata(root.join(rel)).map_err(|e| format!("missing raster asset {rel}: {e}"))?;
        if meta.len() == 0 {
            return Err(format!("raster asset {rel} is empty"));
        }
    }
    let gif_len = fs::metadata(root.join("docs/media/demo.gif"))
        .map_err(|e| e.to_string())?
        .len();
    if gif_len > 2_500_000 {
        return Err(format!(
            "docs/media/demo.gif exceeds 2.5 MB ({gif_len} bytes)"
        ));
    }
    let sc1 = fs::read(root.join("docs/assets/social-card.png")).map_err(|e| e.to_string())?;
    let sc2 = fs::read(root.join("docs/media/social-card-dark.png")).map_err(|e| e.to_string())?;
    if sc1 != sc2 {
        return Err(
            "docs/media/social-card-dark.png must match docs/assets/social-card.png".to_string(),
        );
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let check_only = args.iter().any(|a| a == "--check");
    let root = repo_root();
    let svgs = generate_svgs();

    if check_only {
        match check_assets(&root, &svgs) {
            Ok(()) => {
                println!(
                    "Verified {} SVGs and 5 raster assets under docs/.",
                    svgs.len()
                );
                return ExitCode::SUCCESS;
            }
            Err(err) => {
                eprintln!("asset check failed: {err}");
                return ExitCode::from(2);
            }
        }
    }

    for asset in &svgs {
        let p = root.join(asset.rel_path);
        if let Some(parent) = p.parent()
            && let Err(e) = fs::create_dir_all(parent)
        {
            eprintln!("mkdir failed: {e}");
            return ExitCode::from(2);
        }
        if let Err(e) = fs::write(&p, asset.content.as_bytes()) {
            eprintln!("write {} failed: {e}", asset.rel_path);
            return ExitCode::from(2);
        }
    }

    if let Err(err) = render_rasters(&root) {
        eprintln!("raster render failed: {err}");
        return ExitCode::from(2);
    }
    ExitCode::SUCCESS
}
