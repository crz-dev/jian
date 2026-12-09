use std::time::{SystemTime, UNIX_EPOCH};

use crate::json::escape;
use crate::report::Record;

/// Render a single self-contained HTML file. Data and the brand icon are
/// embedded, so the page works from disk and can be published as-is.

pub fn render(records: &[Record], provider: &str, model: &str) -> String {
    let generated = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let objects: Vec<String> = records.iter().map(Record::json_object).collect();
    let data = format!(
        "{{\"provider\":\"{}\",\"model\":\"{}\",\"generated\":{},\"records\":[{}]}}",
        escape(provider),
        escape(model),
        generated,
        objects.join(",")
    );
    // Avoid a task/error string closing the data script tag.
    let data = data.replace("</", "<\\/");
    let icon = base64(include_bytes!("../assets/jian-icon.png"));
    TEMPLATE
        .replace("__JIAN_DATA__", &data)
        .replace("__JIAN_ICON__", &icon)
}

fn base64(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity((data.len() + 2) / 3 * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = chunk.get(1).copied().unwrap_or(0) as u32;
        let b2 = chunk.get(2).copied().unwrap_or(0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((n >> 6) & 63) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(n & 63) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

const TEMPLATE: &str = r####"
<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="color-scheme" content="dark">
<meta name="theme-color" content="#0e0d0b">
<meta name="description" content="Chinese Jian vs plain Rust across 24 tasks: 11.4% fewer tokens, 3.0x fewer output tokens, and 33.4% lower cost per success.">
<title>Jian 简 · language benchmark</title>
<link rel="icon" id="favicon" href="data:,">
<style>
  :root {
    color-scheme: dark;
    --bg: #0e0d0b;
    --bg-2: #13120f;
    --panel: #171611;
    --panel-2: #1b1a14;
    --ink: #f1ece1;
    --ink-2: #d8d2c4;
    --muted: #a49d8f;
    --faint: #8b8477;
    --rule: rgba(241, 236, 225, 0.12);
    --rule-strong: rgba(241, 236, 225, 0.23);
    --cinnabar: #d8654f;
    --cinnabar-soft: #f28a72;
    --blue: #7a9df5;
    --blue-soft: #a8bdff;
    --ochre: #c9a15a;
    --graphite: #979184;
    --pine: #82c3a3;
    --warn: #ef8268;
    --code-bg: #090908;
    --code-ink: #e8e4da;
    --radius: 4px;
    --maxw: 1180px;
    --ease: cubic-bezier(.22, 1, .36, 1);
    --ease-out: cubic-bezier(.16, 1, .3, 1);
    --sans: "Segoe UI Variable Text", "Segoe UI", "Microsoft YaHei UI", "PingFang SC", "Noto Sans SC", system-ui, sans-serif;
    --display: "Iowan Old Style", "Palatino Linotype", "Palatino", "Book Antiqua", "Songti SC", "Noto Serif SC", "Source Han Serif SC", Georgia, "SimSun", serif;
    --mono: "Cascadia Code", "Cascadia Mono", "Sarasa Mono SC", "Microsoft YaHei UI", "SFMono-Regular", Consolas, "Liberation Mono", monospace;
  }
  * { box-sizing: border-box; }
  html { scroll-behavior: smooth; scroll-padding-top: 92px; }
  body {
    margin: 0;
    background: var(--bg);
    color: var(--ink);
    font: 15.5px/1.65 var(--sans);
    overflow-x: hidden;
    -webkit-font-smoothing: antialiased;
    text-rendering: optimizeLegibility;
  }
  body::before {
    content: "";
    position: fixed;
    inset: 0;
    z-index: -2;
    pointer-events: none;
    background:
      radial-gradient(820px 620px at 82% -8%, rgba(63, 101, 196, 0.18), transparent 68%),
      radial-gradient(680px 540px at -8% 12%, rgba(210, 88, 67, 0.10), transparent 70%),
      linear-gradient(180deg, #0e0d0b 0%, #100f0c 56%, #0e0d0b 100%);
  }
  .page-texture {
    position: fixed;
    inset: 0;
    z-index: -1;
    pointer-events: none;
    opacity: .5;
    background-image:
      radial-gradient(rgba(241, 236, 225, .12) .6px, transparent .6px),
      linear-gradient(rgba(241, 236, 225, .025) 1px, transparent 1px),
      linear-gradient(90deg, rgba(241, 236, 225, .025) 1px, transparent 1px);
    background-size: 28px 28px, 112px 112px, 112px 112px;
    mask-image: radial-gradient(120% 82% at 50% 0%, #000 0 52%, transparent 92%);
  }
  ::selection { background: var(--cinnabar); color: #fff; }
  a { color: var(--blue-soft); text-underline-offset: 3px; }
  a:hover { color: var(--ink); }
  button { font: inherit; }
  button, a { -webkit-tap-highlight-color: transparent; }
  :focus-visible { outline: 1px solid var(--cinnabar-soft); outline-offset: 3px; border-radius: 2px; }
  .skip {
    position: fixed; left: 16px; top: -80px; z-index: 200;
    background: var(--ink); color: var(--bg); padding: 10px 14px; border-radius: 2px;
    font: 700 11px/1 var(--mono); text-decoration: none;
  }
  .skip:focus { top: 12px; }
  .sr-only {
    position: absolute; width: 1px; height: 1px; padding: 0; margin: -1px;
    overflow: hidden; clip: rect(0, 0, 0, 0); white-space: nowrap; border: 0;
  }
  .i { width: 14px; height: 14px; flex: none; fill: none; stroke: currentColor; stroke-width: 1.5; stroke-linecap: round; stroke-linejoin: round; vertical-align: -2px; }
  .i-sm { width: 11px; height: 11px; }
  .muted { color: var(--muted); }
  .hl { color: var(--cinnabar-soft); font-weight: 650; }
  .warn { color: var(--warn); }
  .wrap { width: min(var(--maxw), calc(100% - 48px)); margin: 0 auto; }

  .progress { position: fixed; top: 0; left: 0; right: 0; height: 2px; z-index: 120; background: transparent; }
  .progress i { display: block; height: 100%; width: 0; background: linear-gradient(90deg, var(--cinnabar), var(--blue)); }

  .topbar {
    position: fixed; top: 0; left: 0; right: 0; z-index: 110;
    display: flex; align-items: center; gap: 28px;
    height: 72px; padding: 0 max(24px, calc((100% - var(--maxw)) / 2));
    border-bottom: 1px solid transparent;
    transition: background .35s, border-color .35s, backdrop-filter .35s;
  }
  .topbar.scrolled {
    background: rgba(14, 13, 11, .86);
    border-bottom-color: var(--rule);
    backdrop-filter: blur(18px) saturate(140%);
  }
  .brand { display: inline-flex; align-items: center; gap: 11px; color: var(--ink); text-decoration: none; flex: none; }
  .brand-mark {
    display: grid; place-items: center; width: 30px; height: 30px;
    border: 1px solid var(--cinnabar); color: var(--cinnabar-soft); border-radius: 2px;
    font: 500 16px/1 "Microsoft YaHei UI", var(--sans);
  }
  .brand-word { font: 400 21px/1 var(--display); letter-spacing: -.015em; }
  .nav { display: flex; align-items: center; gap: 26px; margin-left: auto; }
  .nav a {
    position: relative; padding: 9px 0; color: var(--muted); text-decoration: none;
    font: 600 12px/1 var(--sans); letter-spacing: .01em;
  }
  .nav a::after {
    content: ""; position: absolute; left: 0; right: 0; bottom: 2px; height: 1px;
    background: var(--cinnabar); transform: scaleX(0); transform-origin: left;
    transition: transform .24s var(--ease);
  }
  .nav a:hover { color: var(--ink); }
  .nav a:hover::after, .nav a[aria-current="true"]::after { transform: scaleX(1); }
  .nav a[aria-current="true"] { color: var(--ink); }
  .top-actions { display: flex; align-items: center; gap: 8px; margin-left: 4px; }
  .icon-btn {
    display: inline-grid; place-items: center; width: 32px; height: 32px;
    cursor: pointer; border: 1px solid var(--rule); border-radius: 2px;
    color: var(--muted); background: transparent;
    transition: color .18s, border-color .18s, background .18s;
  }
  .icon-btn:hover { color: var(--ink); border-color: var(--rule-strong); background: rgba(241, 236, 225, .04); }
  .icon-btn[aria-pressed="true"] { color: var(--cinnabar-soft); border-color: rgba(210, 88, 67, .55); }
  .repo {
    display: inline-flex; align-items: center; gap: 7px; padding: 8px 10px;
    border: 1px solid var(--rule-strong); border-radius: 2px;
    color: var(--ink); text-decoration: none; font: 600 11px/1 var(--mono);
    transition: border-color .18s, background .18s;
  }
  .repo:hover { border-color: var(--ink); background: rgba(241, 236, 225, .05); }
  .menu-btn { display: none; }
  .mobile-nav { display: none; }

  .hero {
    position: relative; min-height: 92svh; padding: 132px 0 92px;
    display: flex; flex-direction: column; justify-content: center;
    overflow: clip; border-bottom: 1px solid var(--rule);
  }
  .hero-ghost {
    position: absolute; right: 4vw; top: 15vh; z-index: 0; pointer-events: none;
    color: transparent; -webkit-text-stroke: 1px rgba(241, 236, 225, .075);
    font: 500 34vw/1 var(--display); letter-spacing: -.08em;
  }
  .hero-grid {
    position: relative; z-index: 1;
    display: grid; grid-template-columns: minmax(0, 1.1fr) minmax(360px, .9fr);
    gap: clamp(36px, 5.5vw, 84px); align-items: center;
  }
  .hero-main { min-width: 0; }
  .eyebrow {
    display: flex; align-items: center; flex-wrap: wrap; gap: 10px; margin: 0;
    color: var(--muted); font: 600 10.5px/1.3 var(--mono);
    letter-spacing: .14em; text-transform: uppercase;
  }
  .eyebrow-dot { width: 6px; height: 6px; border-radius: 50%; background: var(--cinnabar); box-shadow: 0 0 0 3px rgba(210, 88, 67, .13); }
  .eyebrow-dim { color: var(--faint); letter-spacing: .08em; }
  .hero h1 {
    margin: 24px 0 0; max-width: 720px;
    font: 400 clamp(44px, 4.9vw, 72px)/.98 var(--display);
    letter-spacing: -.045em; text-wrap: balance;
  }
  .hero h1 .line { display: block; overflow: hidden; padding-bottom: .09em; margin-bottom: -.09em; }
  .hero h1 .line > span { display: block; animation: lineUp .8s var(--ease-out) both; }
  .hero h1 .line:nth-child(2) > span { animation-delay: .11s; }
  .hero h1 em { font-style: italic; color: var(--cinnabar-soft); }
  .lede {
    max-width: 600px; margin: 26px 0 0; color: var(--muted);
    font-size: clamp(15px, 1.35vw, 17.5px); line-height: 1.68;
  }
  .ledger {
    display: grid; grid-template-columns: repeat(4, minmax(0, 1fr));
    margin: 32px 0 30px; border-top: 1px solid var(--rule-strong); border-bottom: 1px solid var(--rule);
  }
  .ledger div { padding: 14px 15px 14px 0; border-right: 1px solid var(--rule); min-width: 0; }
  .ledger div:last-child { border-right: 0; padding-right: 0; }
  .ledger b {
    display: block; font: 500 clamp(24px, 2.5vw, 32px)/1 var(--display);
    letter-spacing: -.03em; font-variant-numeric: tabular-nums; white-space: nowrap;
  }
  .ledger span {
    display: block; margin-top: 8px; color: var(--muted);
    font: 600 9.5px/1.3 var(--mono); letter-spacing: .08em; text-transform: uppercase;
  }
  .hero-actions { display: flex; flex-wrap: wrap; gap: 10px; }
  .hero-meta { margin: 20px 0 0; color: var(--faint); font: 600 10px/1.4 var(--mono); letter-spacing: .04em; }
  .btn {
    display: inline-flex; align-items: center; justify-content: center; gap: 8px;
    padding: 11px 15px; border: 1px solid var(--rule-strong); border-radius: 2px;
    color: var(--ink); text-decoration: none; background: transparent;
    font: 600 12px/1 var(--sans); cursor: pointer;
    transition: color .18s, border-color .18s, background .18s, transform .18s;
  }
  .btn:hover { border-color: var(--ink); background: rgba(241, 236, 225, .05); transform: translateY(-1px); }
  .btn-primary { background: var(--ink); border-color: var(--ink); color: var(--bg); }
  .btn-primary:hover { background: var(--cinnabar); border-color: var(--cinnabar); color: #fff; }

  .specimen {
    position: relative; margin: 0; min-width: 0;
    background: var(--code-bg); border: 1px solid var(--rule-strong); border-radius: 3px;
    transform: rotate(.45deg); box-shadow: 0 34px 90px rgba(0, 0, 0, .42);
    animation: specimenIn .9s .2s var(--ease-out) both;
  }
  .specimen figcaption {
    display: flex; justify-content: space-between; gap: 12px; padding: 11px 78px 11px 16px;
    border-bottom: 1px solid rgba(232, 228, 218, .13);
    color: #a39c8d; font: 600 9.5px/1.2 var(--mono); letter-spacing: .09em; text-transform: uppercase;
  }
  .specimen figcaption span:first-child { color: var(--cinnabar-soft); }
  .spec-code {
    margin: 0; padding: 16px 18px; max-height: 250px; overflow: auto;
    color: var(--code-ink); font: 500 11.5px/1.72 var(--mono); tab-size: 2;
  }
  .spec-foot {
    display: flex; justify-content: space-between; gap: 12px; padding: 10px 16px;
    border-top: 1px solid rgba(232, 228, 218, .13);
    color: var(--pine); font: 600 9.5px/1.2 var(--mono);
  }
  .seal {
    position: absolute; top: -18px; right: 16px; width: 52px; height: 52px; padding: 5px;
    border: 1px solid var(--cinnabar); border-radius: 50%; background: var(--bg);
    object-fit: contain; transform: rotate(-4deg);
    box-shadow: 0 8px 22px rgba(0, 0, 0, .45);
  }
  .scroll-cue {
    position: absolute; left: max(24px, calc((100% - var(--maxw)) / 2)); bottom: 26px;
    display: flex; align-items: center; gap: 14px; color: var(--faint); text-decoration: none;
    font: 600 9.5px/1 var(--mono); letter-spacing: .14em; text-transform: uppercase;
  }
  .scroll-cue i { position: relative; width: 38px; height: 1px; background: var(--rule-strong); overflow: hidden; }
  .scroll-cue i::after {
    content: ""; position: absolute; left: -30%; top: 0; width: 30%; height: 1px;
    background: var(--cinnabar); animation: scrollLine 2.2s ease-in-out infinite;
  }
  .scroll-cue:hover { color: var(--ink); }

  .section { width: min(var(--maxw), calc(100% - 48px)); margin: 0 auto; padding: 96px 0 0; }
  .section-head {
    display: grid; grid-template-columns: minmax(0, 1fr) 340px; gap: 48px; align-items: end;
    margin-bottom: 34px; padding-top: 22px; border-top: 1px solid var(--rule-strong);
  }
  .kicker {
    display: flex; align-items: center; gap: 10px; margin: 0 0 12px;
    color: var(--faint); font: 600 10px/1 var(--mono);
    letter-spacing: .13em; text-transform: uppercase;
  }
  .kicker span { color: var(--cinnabar-soft); }
  .section h2 {
    margin: 0; max-width: 820px;
    font: 400 clamp(32px, 4.4vw, 50px)/1.04 var(--display);
    letter-spacing: -.035em; text-wrap: balance;
  }
  .section-note { margin: 0 0 4px; color: var(--muted); font-size: 13px; line-height: 1.62; }
  .panel { position: relative; min-width: 0; padding: 26px 0 0; border-top: 1px solid var(--rule-strong); background: transparent; }
  .panel-kicker { margin: 0 0 9px; color: var(--faint); font: 600 10px/1.3 var(--mono); letter-spacing: .12em; text-transform: uppercase; }
  .panel h3 { margin: 0; font: 400 25px/1.08 var(--display); letter-spacing: -.022em; text-wrap: balance; }
  .panel p { color: var(--muted); font-size: 13.5px; line-height: 1.64; }
  .panel p strong { color: var(--ink); font-weight: 650; }
  .panel-head { display: flex; align-items: flex-start; justify-content: space-between; gap: 22px; flex-wrap: wrap; }
  .small { font-size: 12px !important; }
  .stamp {
    flex: 0 0 auto; align-self: flex-start; color: var(--faint);
    border: 1px solid var(--rule); border-radius: 2px; padding: 5px 7px;
    font: 600 9.5px/1 var(--mono); letter-spacing: .08em; text-transform: uppercase;
  }

  .kpis {
    display: grid; grid-template-columns: repeat(4, minmax(0, 1fr));
    margin: 0 0 42px; border-top: 1px solid var(--rule-strong); border-bottom: 1px solid var(--rule);
  }
  .kpi { position: relative; min-width: 0; padding: 20px 22px 20px 0; border-right: 1px solid var(--rule); }
  .kpi:last-child { border-right: 0; padding-right: 0; }
  .kpi::before { content: ""; position: absolute; top: -1px; left: 0; width: 30px; height: 1px; background: var(--c, var(--cinnabar)); }
  .kpi-k { color: var(--faint); font: 600 10px/1.35 var(--mono); letter-spacing: .09em; text-transform: uppercase; }
  .kpi-value {
    display: block; margin-top: 12px; color: var(--ink);
    font: 500 clamp(29px, 3vw, 37px)/1 var(--display);
    letter-spacing: -.035em; font-variant-numeric: tabular-nums; white-space: nowrap;
  }
  .kpi-value.good { color: var(--ink); }
  .kpi-value.bad { color: var(--cinnabar-soft); }
  .kpi-value.gray { color: var(--graphite); }
  .kpi-s { margin-top: 9px; color: var(--muted); font-size: 11.5px; line-height: 1.42; }
  .kpi-s b { color: var(--ink); font-weight: 650; }

  .headline-grid { display: grid; grid-template-columns: minmax(0, 1.4fr) minmax(0, .8fr); gap: 48px; align-items: start; }
  .feature h3 { max-width: 680px; font-size: clamp(27px, 3.1vw, 39px); line-height: 1.05; }
  .feature h3 .hl { font-size: 1.04em; }
  .feature-top { display: flex; align-items: flex-start; justify-content: space-between; gap: 22px; }
  .feature-note { margin-top: 18px !important; padding-top: 14px; border-top: 1px solid var(--rule); font-size: 12px !important; }
  .duo-bars { display: grid; gap: 14px; margin-top: 24px; }
  .duo-row { display: grid; grid-template-columns: 92px minmax(0, 1fr) 118px; gap: 14px; align-items: center; }
  .duo-label { display: flex; align-items: center; gap: 7px; color: var(--muted); font: 600 10.5px/1 var(--mono); }
  .duo-label i { width: 7px; height: 7px; border-radius: 50%; background: var(--c); flex: 0 0 auto; }
  .duo-track { height: 8px; border-radius: 2px; background: rgba(241, 236, 225, .07); overflow: hidden; }
  .duo-fill {
    height: 100%; border-radius: 2px; background: var(--c);
    transform: scaleX(0); transform-origin: left;
    transition: transform .7s var(--ease-out);
  }
  .reveal.in .duo-fill { transform: scaleX(1); }
  .duo-value { text-align: right; color: var(--muted); font: 600 10.5px/1.2 var(--mono); font-variant-numeric: tabular-nums; }
  .duo-value b { color: var(--ink); font-weight: 700; }
  .explain { border-left: 1px solid var(--rule); padding-left: 30px; }
  .explain h3 { font-size: 24px; }
  .stat-list { margin: 20px 0 0; border-top: 1px solid var(--rule); }
  .stat-list div { display: flex; justify-content: space-between; gap: 16px; padding: 10px 0; border-bottom: 1px solid var(--rule); }
  .stat-list dt { color: var(--faint); font: 600 9.5px/1.3 var(--mono); letter-spacing: .06em; text-transform: uppercase; }
  .stat-list dd { margin: 0; color: var(--muted); font: 600 10.5px/1.3 var(--mono); text-align: right; font-variant-numeric: tabular-nums; }
  .stat-list dd b { color: var(--ink); font-weight: 700; }

  .surface-tabs {
    display: grid; grid-template-columns: repeat(4, minmax(0, 1fr));
    border-top: 1px solid var(--rule-strong); border-bottom: 1px solid var(--rule);
    margin-bottom: 30px;
  }
  .surface-tab {
    position: relative; text-align: left; cursor: pointer; min-width: 0;
    padding: 20px 20px 18px 0; border: 0; border-right: 1px solid var(--rule); border-radius: 0;
    background: transparent; color: var(--muted);
    transition: color .2s, background .2s;
  }
  .surface-tab:last-child { border-right: 0; padding-right: 0; }
  .surface-tab:hover { background: rgba(241, 236, 225, .028); color: var(--ink); }
  .surface-tab[aria-selected="true"] { color: var(--ink); }
  .surface-tab[aria-selected="true"]::before {
    content: ""; position: absolute; top: -1px; left: 0; right: 19px; height: 2px; background: var(--c);
  }
  .surface-tab .num { color: var(--c); font: 600 10px/1 var(--mono); letter-spacing: .1em; }
  .surface-tab strong { display: block; margin: 10px 0 5px; font: 400 22px/1 var(--display); letter-spacing: -.02em; }
  .surface-tab .role { display: block; color: var(--faint); font: 600 9.5px/1.3 var(--mono); letter-spacing: .08em; text-transform: uppercase; }
  .surface-tab small { display: block; margin-top: 9px; color: var(--muted); font-size: 12px; line-height: 1.5; }

  .surfaces-grid { display: grid; grid-template-columns: minmax(0, 1.35fr) minmax(0, .65fr); gap: 40px; align-items: start; }
  .surface-why { position: sticky; top: 96px; min-width: 0; padding-top: 26px; border-top: 1px solid var(--rule-strong); }
  .surface-why h3 { margin: 0; font: 400 27px/1.05 var(--display); letter-spacing: -.02em; }
  .surface-why h3 .role { display: block; margin-top: 6px; color: var(--faint); font: 600 9.5px/1.3 var(--mono); letter-spacing: .09em; text-transform: uppercase; }
  .surface-why p { color: var(--muted); font-size: 13px; line-height: 1.6; }
  .diff-label { margin: 20px 0 8px; color: var(--faint); font: 600 9.5px/1 var(--mono); letter-spacing: .1em; text-transform: uppercase; }
  .diff-strip { display: flex; flex-wrap: wrap; gap: 6px; }
  .diff-chip {
    display: inline-flex; align-items: center; gap: 7px; padding: 6px 8px;
    border: 1px solid var(--rule); border-radius: 2px; color: var(--muted);
    background: rgba(241, 236, 225, .025); font: 600 10px/1 var(--mono);
  }
  .diff-chip b { color: var(--ink); font-weight: 700; }
  .diff-chip i { color: var(--faint); font-style: normal; }
  .surface-facts { margin-top: 22px; border-top: 1px solid var(--rule); }
  .surface-facts div { display: flex; justify-content: space-between; gap: 16px; padding: 9px 0; border-bottom: 1px solid var(--rule); }
  .surface-facts span { color: var(--faint); font: 600 9.5px/1.3 var(--mono); letter-spacing: .07em; text-transform: uppercase; }
  .surface-facts b { color: var(--ink-2); font-weight: 600; font-size: 10.5px; text-align: right; }

  .code-panel {
    padding: 0; overflow: hidden; border: 1px solid var(--rule-strong); border-radius: 3px;
    background: var(--code-bg);
  }
  .code-top { display: flex; align-items: center; gap: 12px; padding: 12px 16px; border-bottom: 1px solid rgba(232, 228, 218, .12); background: rgba(255, 255, 255, .018); }
  .code-file { display: flex; align-items: center; gap: 8px; color: var(--code-ink); font: 600 10.5px/1 var(--mono); }
  .code-file i { width: 6px; height: 6px; border-radius: 50%; background: var(--c, var(--cinnabar)); flex: 0 0 auto; }
  .code-role { margin-left: auto; color: #8f8879; font: 600 9.5px/1 var(--mono); letter-spacing: .08em; text-transform: uppercase; }
  .code-actions { display: flex; align-items: center; gap: 8px; }
  .ghost-btn {
    display: inline-flex; align-items: center; gap: 7px; cursor: pointer;
    border: 1px solid rgba(232, 228, 218, .18); border-radius: 2px; color: #c9c2b4;
    background: transparent; padding: 6px 9px; font: 600 9.5px/1 var(--mono);
    transition: color .18s, border-color .18s, background .18s;
  }
  .ghost-btn:hover { color: var(--ink); border-color: rgba(232, 228, 218, .4); background: rgba(255, 255, 255, .04); }
  .ghost-btn.copied { color: var(--pine); border-color: rgba(130, 195, 163, .45); }
  .code {
    margin: 0; padding: 22px 20px; overflow: auto; max-height: 520px;
    background: var(--code-bg); color: var(--code-ink);
    font: 500 12.5px/1.75 var(--mono); tab-size: 2;
  }
  .code .kw, .spec-code .kw { color: #e06a55; }
  .code .ty, .spec-code .ty { color: #8fb0e8; }
  .code .str, .spec-code .str { color: #c9b98a; }
  .code .num, .spec-code .num { color: #d8d2c4; }
  .code .com, .spec-code .com { color: #837c6e; font-style: italic; }
  .code .fn, .spec-code .fn { color: #e8e4da; }
  .runbar { display: flex; align-items: center; gap: 12px; padding: 11px 16px; border-top: 1px solid rgba(232, 228, 218, .12); }
  .run-btn {
    display: inline-flex; align-items: center; gap: 7px; cursor: pointer;
    border: 0; border-radius: 2px; padding: 8px 10px;
    color: #fff; background: var(--cinnabar); font: 600 9.5px/1 var(--mono);
    transition: background .18s, transform .18s;
  }
  .run-btn:hover { background: var(--cinnabar-soft); transform: translateY(-1px); }
  .run-note { color: #8f8879; font: 600 9.5px/1.3 var(--mono); }
  .sample-output {
    margin: 0; padding: 0 16px; max-height: 0; overflow: hidden;
    border-top: 0 solid rgba(232, 228, 218, .12); background: #080807;
    color: var(--pine); font: 500 11.5px/1.75 var(--mono);
    transition: max-height .45s var(--ease), padding .45s var(--ease), border-top-width .45s;
  }
  .sample-output.on { max-height: 180px; padding: 13px 16px; border-top-width: 1px; }
  .sample-output .dim { color: #8f8879; }
  .sample-output .out { color: var(--ink); }

  .bench-grid { display: grid; grid-template-columns: minmax(0, 1.35fr) minmax(0, .65fr); gap: 48px; align-items: start; }
  .chart-tools { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  .seg { display: inline-flex; border: 1px solid var(--rule); border-radius: 2px; overflow: hidden; }
  .seg button {
    cursor: pointer; border: 0; border-right: 1px solid var(--rule); padding: 7px 9px;
    color: var(--faint); background: transparent; font: 600 9.5px/1 var(--mono);
    transition: color .18s, background .18s;
  }
  .seg button:last-child { border-right: 0; }
  .seg button:hover { color: var(--ink); }
  .seg button.on { color: var(--bg); background: var(--ink); }
  .bars { display: grid; gap: 8px; margin-top: 22px; }
  .bar-row {
    display: grid; grid-template-columns: 150px minmax(0, 1fr) 112px; gap: 12px; align-items: center;
    padding: 7px 0; border-bottom: 1px solid rgba(241, 236, 225, .07);
    transition: background .18s;
  }
  .bar-row:hover { background: rgba(241, 236, 225, .025); }
  .bar-label { display: flex; align-items: center; gap: 8px; min-width: 0; }
  .bar-label i { width: 7px; height: 7px; border-radius: 50%; background: var(--c); flex: 0 0 auto; }
  .bar-label b { font-size: 12px; font-weight: 650; white-space: nowrap; }
  .bar-label small { color: var(--faint); font: 600 9.5px/1 var(--mono); white-space: nowrap; }
  .bar-track { position: relative; height: 16px; border-radius: 2px; background: rgba(241, 236, 225, .06); }
  .bar-track .mid { position: absolute; left: 50%; top: -3px; bottom: -3px; width: 1px; background: var(--rule-strong); z-index: 2; }
  .bar-fill {
    position: absolute; top: 3px; bottom: 3px; border-radius: 2px; background: var(--c);
    transform: scaleX(0); transition: transform .7s var(--ease-out);
  }
  .bar-fill.neg { right: 50%; transform-origin: right; }
  .bar-fill.pos { left: 50%; transform-origin: left; }
  .bar-fill.abs { left: 0; transform-origin: left; }
  .reveal.in .bar-fill { transform: scaleX(1); }
  .bar-value { text-align: right; color: var(--muted); font: 600 10px/1.2 var(--mono); font-variant-numeric: tabular-nums; white-space: nowrap; }
  .bar-value b { display: block; color: var(--ink); font-weight: 700; }
  .bar-value small { display: block; margin-top: 4px; color: var(--faint); font-size: 9.5px; }
  .bar-value.good b { color: var(--pine); }
  .bar-value.bad b { color: var(--cinnabar-soft); }
  .bar-axis { display: flex; justify-content: space-between; margin: 9px 124px 0 162px; color: var(--faint); font: 600 9.5px/1 var(--mono); }
  .chart-note { margin: 16px 0 0 !important; padding-top: 12px; border-top: 1px solid var(--rule); font-size: 11px !important; }
  .chart-note b { color: var(--ink); font-weight: 650; }

  .output-callout {
    display: flex; align-items: center; gap: 16px; margin: 22px 0 24px;
    padding: 16px 0; border-top: 1px solid var(--rule); border-bottom: 1px solid var(--rule);
  }
  .output-callout b {
    font: 500 clamp(38px, 4.3vw, 54px)/1 var(--display);
    color: var(--cinnabar-soft); letter-spacing: -.04em; font-variant-numeric: tabular-nums;
  }
  .output-callout span { color: var(--muted); font-size: 12.5px; line-height: 1.4; }
  .output-callout small { display: block; margin-top: 3px; color: var(--faint); font: 600 9.5px/1.3 var(--mono); }
  .anatomy { display: grid; gap: 14px; }
  .anatomy-row { display: grid; grid-template-columns: 70px minmax(0, 1fr) 126px; gap: 12px; align-items: center; }
  .anatomy-label { display: flex; align-items: center; gap: 6px; color: var(--muted); font: 600 10px/1 var(--mono); }
  .anatomy-label i { width: 6px; height: 6px; border-radius: 50%; background: var(--c); flex: 0 0 auto; }
  .anatomy-track { height: 10px; display: flex; border-radius: 2px; overflow: hidden; background: rgba(241, 236, 225, .06); }
  .anatomy-in { height: 100%; background: #5a554b; transform-origin: left; transform: scaleX(0); transition: transform .7s var(--ease-out); }
  .anatomy-out { height: 100%; background: var(--cinnabar); transform-origin: left; transform: scaleX(0); transition: transform .7s var(--ease-out) .08s; }
  .reveal.in .anatomy-in, .reveal.in .anatomy-out { transform: scaleX(1); }
  .anatomy-total { text-align: right; color: var(--muted); font: 600 10px/1.2 var(--mono); font-variant-numeric: tabular-nums; }
  .anatomy-total b { color: var(--ink); font-weight: 700; }
  .anatomy-total small { display: block; margin-top: 3px; color: var(--faint); font-size: 9px; }
  .legend { display: flex; flex-wrap: wrap; gap: 14px; margin-top: 16px; color: var(--faint); font: 600 9.5px/1.3 var(--mono); }
  .legend span { display: inline-flex; align-items: center; gap: 6px; }
  .legend i { width: 7px; height: 7px; border-radius: 1px; display: inline-block; }

  .table-panel { margin-top: 48px; }
  .table-head { display: flex; align-items: flex-start; justify-content: space-between; gap: 22px; flex-wrap: wrap; }
  .table-tools { display: flex; align-items: center; gap: 8px; }
  .select {
    appearance: none; cursor: pointer; border: 1px solid var(--rule); border-radius: 2px;
    background: transparent; color: var(--muted); padding: 7px 9px;
    font: 600 9.5px/1 var(--mono);
  }
  .select:hover { color: var(--ink); border-color: var(--rule-strong); }
  .table-wrap { overflow-x: auto; margin-top: 18px; }
  #table-note { margin: 14px 0 0 !important; padding-top: 10px; border-top: 1px solid var(--rule); }
  table { width: 100%; border-collapse: collapse; min-width: 780px; }
  th, td { padding: 10px 8px; border-bottom: 1px solid var(--rule); text-align: right; font-variant-numeric: tabular-nums; }
  th:first-child, td:first-child { text-align: left; }
  th {
    color: var(--faint); font: 700 10px/1.2 var(--mono); letter-spacing: .07em; text-transform: uppercase;
    border-bottom: 1px solid var(--rule-strong);
  }
  th small { display: block; margin-top: 3px; color: var(--faint); font: 600 9px/1 var(--mono); letter-spacing: .03em; text-transform: none; }
  td { color: var(--muted); font: 500 10.5px/1.25 var(--mono); }
  td b { color: var(--ink); font-weight: 650; }
  tbody tr:hover td { background: rgba(241, 236, 225, .025); }
  .task-cell { display: flex; flex-direction: column; gap: 2px; }
  .task-cell b { color: var(--ink); font-weight: 650; font-size: 11px; }
  .task-cell small { color: var(--faint); font: 600 9px/1.2 var(--mono); letter-spacing: .06em; text-transform: uppercase; }
  td.best b { color: var(--pine); }
  td.best b::after {
    content: ""; display: inline-block; width: 4px; height: 4px; margin-left: 4px;
    border-radius: 50%; background: var(--pine); vertical-align: 2px;
  }
  .delta { font-weight: 700; }
  .delta small { display: block; margin-top: 3px; color: var(--faint); font: 500 9px/1 var(--mono); }
  .delta.good { color: var(--pine); }
  .delta.bad { color: var(--cinnabar-soft); }
  .delta.flat { color: var(--faint); }

  .evidence-grid { display: grid; grid-template-columns: minmax(0, 1.1fr) minmax(0, .9fr); gap: 48px; align-items: start; }
  .task-bars { display: grid; gap: 0; margin-top: 18px; }
  .task-row {
    display: grid; grid-template-columns: 180px minmax(0, 1fr) 116px; gap: 12px; align-items: center;
    padding: 10px 0; border-bottom: 1px solid var(--rule);
  }
  .task-name { min-width: 0; }
  .task-name b { display: block; color: var(--ink); font-size: 11.5px; font-weight: 650; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .task-name small { display: block; margin-top: 3px; color: var(--faint); font: 600 9.5px/1.3 var(--mono); letter-spacing: .04em; }
  .task-track { height: 8px; border-radius: 2px; background: rgba(241, 236, 225, .06); overflow: hidden; }
  .task-fill {
    display: block; height: 100%; border-radius: 2px; background: var(--c);
    transform: scaleX(0); transform-origin: left; transition: transform .7s var(--ease-out);
  }
  .reveal.in .task-fill { transform: scaleX(1); }
  .task-val { text-align: right; color: var(--muted); font: 600 10px/1.2 var(--mono); font-variant-numeric: tabular-nums; }
  .task-val b { display: block; color: var(--pine); font-weight: 700; }
  .task-row.loss .task-val b { color: var(--cinnabar-soft); }
  .task-val small { display: block; margin-top: 3px; color: var(--faint); font-size: 9.5px; white-space: nowrap; }
  .insight { margin: 24px 0 0 !important; font-size: 14px !important; color: var(--ink-2) !important; }
  .insight b { color: var(--cinnabar-soft); }

  .pipeline {
    display: grid; grid-template-columns: repeat(6, minmax(0, 1fr));
    margin: 0 0 42px; border-top: 1px solid var(--rule-strong); border-bottom: 1px solid var(--rule);
  }
  .pipe-node { position: relative; padding: 18px 16px 18px 0; border-right: 1px solid var(--rule); min-width: 0; }
  .pipe-node:last-child { border-right: 0; padding-right: 0; }
  .pipe-node::after {
    content: "→"; position: absolute; right: -7px; top: 50%; transform: translateY(-50%);
    padding: 0 3px; background: var(--bg); color: var(--faint); font: 500 12px/1 var(--mono);
  }
  .pipe-node:last-child::after { display: none; }
  .pipe-node .n { color: var(--cinnabar-soft); font: 600 9.5px/1 var(--mono); letter-spacing: .1em; }
  .pipe-node b { display: block; margin-top: 8px; color: var(--ink); font: 400 17px/1.1 var(--display); }
  .pipe-node span { display: block; margin-top: 5px; color: var(--faint); font-size: 10.5px; line-height: 1.35; }
  .loop-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 48px; }
  .loop-stats { display: grid; margin-top: 18px; }
  .loop-stat { display: grid; grid-template-columns: 100px 1fr; gap: 14px; align-items: baseline; padding: 11px 0; border-bottom: 1px solid var(--rule); }
  .loop-stat:last-child { border-bottom: 0; padding-bottom: 0; }
  .loop-stat b { color: var(--ink); font: 500 19px/1 var(--display); letter-spacing: -.02em; }
  .loop-stat span { color: var(--muted); font-size: 11.5px; line-height: 1.4; }
  .term { margin-top: 16px; border: 1px solid var(--rule); border-radius: 2px; background: var(--code-bg); padding: 13px 15px; }
  .term div { color: #b8b1a3; font: 500 10.5px/1.9 var(--mono); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .term b { color: var(--pine); font-weight: 600; }
  .term .prompt { color: var(--cinnabar-soft); }
  .language-row { display: grid; grid-template-columns: 1fr 1fr; gap: 48px; margin-top: 42px; padding-top: 26px; border-top: 1px solid var(--rule-strong); }
  .status-label { margin-bottom: 8px; color: var(--faint); font: 600 9.5px/1 var(--mono); letter-spacing: .1em; text-transform: uppercase; }
  .chips { display: flex; flex-wrap: wrap; gap: 5px; }
  .chip {
    padding: 5px 7px; border: 1px solid var(--rule); border-radius: 2px;
    color: var(--muted); background: transparent; font: 600 9.5px/1 var(--mono);
  }
  .chip.no { color: var(--faint); border-style: dashed; }

  .method-grid { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 48px; }
  .method-grid .panel h3 { font-size: 22px; }
  .method-grid .panel p { margin-bottom: 0; }
  .model-id { display: block; margin-top: 10px; color: var(--faint); font: 600 9.5px/1.4 var(--mono); overflow-wrap: anywhere; }
  .provenance { margin-top: 26px; color: var(--faint); font: 600 9.5px/1.6 var(--mono); letter-spacing: .02em; }
  .links { display: flex; flex-wrap: wrap; gap: 20px; margin-top: 26px; padding-top: 18px; border-top: 1px solid var(--rule); }
  .links a {
    display: inline-flex; align-items: center; gap: 6px; color: var(--ink); text-decoration: none;
    font: 600 10.5px/1 var(--mono); padding-bottom: 4px; border-bottom: 1px solid var(--rule-strong);
  }
  .links a:hover { color: var(--cinnabar-soft); border-color: var(--cinnabar); }

  .cta-band {
    width: min(var(--maxw), calc(100% - 48px)); margin: 96px auto 0;
    padding: 38px 0; border-top: 1px solid var(--rule-strong); border-bottom: 1px solid var(--rule);
    display: flex; align-items: center; justify-content: space-between; gap: 30px; flex-wrap: wrap;
  }
  .cta-band h2 { margin: 8px 0 0; max-width: 660px; font: 400 clamp(26px, 3vw, 36px)/1.1 var(--display); letter-spacing: -.03em; }
  .cta-actions { display: flex; flex-wrap: wrap; gap: 10px; }
  .foot {
    width: min(var(--maxw), calc(100% - 48px)); margin: 0 auto; padding: 22px 0 40px;
    display: flex; flex-wrap: wrap; justify-content: space-between; gap: 14px;
    color: var(--faint); font: 500 10px/1.6 var(--mono);
  }
  .foot a { color: var(--muted); text-decoration: none; }
  .foot a:hover { color: var(--ink); }
  .foot .mark-mini {
    display: inline-grid; place-items: center; width: 21px; height: 21px; margin-right: 8px;
    border: 1px solid var(--cinnabar); border-radius: 2px; color: var(--cinnabar-soft);
    vertical-align: middle; font: 500 12px/1 "Microsoft YaHei UI", var(--sans);
  }
  .foot-left { display: flex; align-items: center; }

  .reveal { opacity: 0; transform: translateY(14px); transition: opacity .56s var(--ease), transform .56s var(--ease); }
  .reveal.in { opacity: 1; transform: none; }
  .empty { color: var(--muted); padding: 18px 0; font-size: 12px; }

  @keyframes lineUp { from { opacity: 0; transform: translateY(26px); } to { opacity: 1; transform: none; } }
  @keyframes specimenIn { from { opacity: 0; transform: translateY(18px) rotate(1.4deg); } to { opacity: 1; transform: rotate(.45deg); } }
  @keyframes scrollLine { 0% { left: -30%; } 70%, 100% { left: 110%; } }

  @media (min-width: 1100px) {
    .table-wrap { overflow: visible; }
    th { position: sticky; top: 72px; z-index: 2; background: var(--bg); }
  }
  @media (max-width: 1080px) {
    .nav { gap: 18px; }
    .hero-grid { grid-template-columns: minmax(0, 1fr) minmax(330px, .85fr); gap: 38px; }
    .ledger b { font-size: 26px; }
    .headline-grid, .bench-grid, .evidence-grid { grid-template-columns: 1fr; gap: 38px; }
    .explain { border-left: 0; padding-left: 0; }
    .surfaces-grid { grid-template-columns: 1fr; }
    .surface-why { position: static; }
    .loop-grid, .language-row, .method-grid { grid-template-columns: 1fr 1fr; }
    .method-grid { gap: 38px; }
    .method-grid .panel:last-child { grid-column: 1 / -1; }
    .pipeline { grid-template-columns: repeat(3, minmax(0, 1fr)); }
    .pipe-node:nth-child(3)::after, .pipe-node:nth-child(6)::after { display: none; }
  }
  @media (max-width: 900px) {
    .nav { display: none; }
    .menu-btn { display: inline-grid; }
    .repo span { display: none; }
    .repo .i-sm { display: none; }
    .repo { padding: 8px; }
    .mobile-nav {
      position: absolute; left: 16px; right: 16px; top: 66px; z-index: 130;
      display: grid; gap: 2px; padding: 8px;
      background: var(--bg-2); border: 1px solid var(--rule-strong); border-radius: 3px;
      box-shadow: 0 24px 60px rgba(0, 0, 0, .45);
    }
    .mobile-nav[hidden] { display: none; }
    .mobile-nav a { padding: 11px 12px; color: var(--ink); text-decoration: none; font: 600 13px/1.2 var(--sans); border-radius: 2px; }
    .mobile-nav a:hover { background: rgba(241, 236, 225, .05); }
    .hero { min-height: 0; padding: 118px 0 76px; }
    .hero-grid { grid-template-columns: 1fr; gap: 44px; }
    .hero-ghost { display: none; }
    .specimen { transform: none; max-width: 620px; animation-name: none; }
    .scroll-cue { display: none; }
    .kpis { grid-template-columns: 1fr 1fr; }
    .kpi:nth-child(2) { border-right: 0; }
    .kpi:nth-child(3), .kpi:nth-child(4) { border-top: 1px solid var(--rule); }
    .kpi:nth-child(3) { padding-top: 20px; }
    .section { padding-top: 74px; }
    .section-head { grid-template-columns: 1fr; gap: 14px; }
    .section-note { max-width: 620px; }
    .surface-tabs { grid-template-columns: 1fr 1fr; }
    .surface-tab:nth-child(2) { border-right: 0; }
    .surface-tab:nth-child(3), .surface-tab:nth-child(4) { border-top: 1px solid var(--rule); }
  }
  @media (max-width: 700px) {
    .wrap, .section, .cta-band, .foot { width: calc(100% - 32px); }
    .topbar { padding: 0 16px; gap: 12px; }
    .brand-word { font-size: 19px; }
    .hero { padding-top: 104px; }
    .hero h1 { font-size: clamp(42px, 11vw, 56px); }
    .lede { font-size: 15px; }
    .ledger { grid-template-columns: 1fr 1fr; }
    .ledger div { padding: 13px 14px 13px 0; }
    .ledger div:nth-child(2) { border-right: 0; padding-right: 0; }
    .ledger div:nth-child(3), .ledger div:nth-child(4) { border-top: 1px solid var(--rule); }
    .spec-code { max-height: 190px; font-size: 10.5px; }
    .section h2 { font-size: clamp(30px, 9vw, 40px); }
    .kpis { grid-template-columns: 1fr; }
    .kpi { border-right: 0; padding-right: 0; }
    .kpi + .kpi { border-top: 1px solid var(--rule); }
    .duo-row { grid-template-columns: 76px minmax(0, 1fr) 104px; gap: 10px; }
    .surface-tabs { grid-template-columns: 1fr; }
    .surface-tab { border-right: 0; padding-right: 0; }
    .surface-tab + .surface-tab { border-top: 1px solid var(--rule); }
    .surface-tab[aria-selected="true"]::before { right: 0; }
    .bar-row { grid-template-columns: 108px minmax(0, 1fr) 86px; gap: 8px; }
    .bar-label small { display: none; }
    .bar-axis { margin-left: 116px; margin-right: 94px; }
    .anatomy-row { grid-template-columns: 58px minmax(0, 1fr) 104px; gap: 8px; }
    .task-row { grid-template-columns: 110px minmax(0, 1fr) 92px; gap: 8px; }
    .task-name small { display: none; }
    .pipeline { grid-template-columns: 1fr 1fr; }
    .pipe-node:nth-child(2n)::after { display: none; }
    .pipe-node:nth-child(3)::after { display: block; }
    .loop-grid, .language-row, .method-grid { grid-template-columns: 1fr; }
    .method-grid .panel:last-child { grid-column: auto; }
    .cta-band { align-items: flex-start; flex-direction: column; }
    .table-wrap { overflow: visible; }
    #task-table { min-width: 0; display: block; }
    #task-table thead { display: none; }
    #task-table tbody { display: block; }
    #task-table tr {
      display: grid; grid-template-columns: 1fr 1fr;
      gap: 10px 18px; padding: 12px 0; border-bottom: 1px solid var(--rule);
    }
    #task-table td { border: 0; padding: 0; text-align: left; display: block; }
    #task-table td:first-child { grid-column: 1 / -1; margin-bottom: 2px; }
    #task-table td.delta { grid-column: 1 / -1; padding-top: 8px; border-top: 1px solid var(--rule); }
    #task-table td:not(:first-child)::before {
      content: attr(data-label); display: block; margin-bottom: 4px;
      color: var(--faint); font: 600 9.5px/1 var(--mono); letter-spacing: .06em; text-transform: uppercase;
    }
    #task-table td b { font-size: 12px; }
    .foot { flex-direction: column; }
  }
  @media (max-width: 560px) {
    .specimen figcaption span:last-child { display: none; }
  }
  @media (max-width: 520px) {
    .eyebrow-dim { display: none; }
    .hero-actions .btn { flex: 1 1 auto; }
    .ledger b { font-size: 23px; }
    .specimen figcaption { font-size: 9px; }
    .output-callout { align-items: flex-start; }
    .output-callout b { font-size: 40px; }
    .theme-note { display: none; }
  }
  @media (prefers-reduced-motion: reduce) {
    html { scroll-behavior: auto; }
    *, *::before, *::after { animation-duration: .01ms !important; animation-iteration-count: 1 !important; transition-duration: .01ms !important; }
    .reveal, .reveal.in { opacity: 1 !important; transform: none !important; }
    .duo-fill, .bar-fill, .anatomy-in, .anatomy-out, .task-fill { transform: scaleX(1) !important; }
  }

</style>
</head>
<body>
<noscript><style>.reveal{opacity:1!important;transform:none!important}</style></noscript>
<a class="skip" href="#overview">Skip to the results</a>
<svg xmlns="http://www.w3.org/2000/svg" style="display:none" aria-hidden="true">
  <symbol id="i-arrow-right" viewBox="0 0 16 16"><path d="M2.5 8h10M9 4.5 12.5 8 9 11.5"/></symbol>
  <symbol id="i-arrow-down" viewBox="0 0 16 16"><path d="M8 2.5v10M4.5 9 8 12.5 11.5 9"/></symbol>
  <symbol id="i-arrow-up" viewBox="0 0 16 16"><path d="M4 12 12 4M6 4h6v6"/></symbol>
  <symbol id="i-copy" viewBox="0 0 16 16"><rect x="5.5" y="5.5" width="8" height="8" rx="1.5"/><path d="M10.5 5.5v-2a1 1 0 0 0-1-1h-6a1 1 0 0 0-1 1v6a1 1 0 0 0 1 1h2"/></symbol>
  <symbol id="i-check" viewBox="0 0 16 16"><path d="m2.5 8.5 3.5 3.5 7.5-8"/></symbol>
  <symbol id="i-play" viewBox="0 0 16 16"><path d="M5 3.2 12.5 8 5 12.8Z"/></symbol>
  <symbol id="i-download" viewBox="0 0 16 16"><path d="M8 2.5v8M4.8 7.3 8 10.5l3.2-3.2M3 13.5h10"/></symbol>
  <symbol id="i-sound" viewBox="0 0 16 16"><path d="M2.5 6h2L8 3.2v9.6L4.5 10h-2Z"/><path d="M10.5 5.8a3.2 3.2 0 0 1 0 4.4M12.3 4a5.8 5.8 0 0 1 0 8"/></symbol>
  <symbol id="i-menu" viewBox="0 0 16 16"><path d="M2.5 4.5h11M2.5 8h11M2.5 11.5h11"/></symbol>
  <symbol id="i-close" viewBox="0 0 16 16"><path d="m4 4 8 8M12 4l-8 8"/></symbol>
  <symbol id="i-github" viewBox="0 0 16 16"><path fill="currentColor" stroke="none" d="M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27.68 0 1.36.09 2 .27 1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.01 8.01 0 0 0 16 8c0-4.42-3.58-8-8-8z"/></symbol>
</svg>
<div class="page-texture" aria-hidden="true"></div>
<div class="progress" aria-hidden="true"><i id="progress-bar"></i></div>
<header class="topbar" id="topbar">
  <a class="brand" href="#top" aria-label="Jian home"><span class="brand-mark">简</span><span class="brand-word">Jian</span></a>
  <nav class="nav" aria-label="Sections">
    <a href="#overview" data-section="overview">Summary</a>
    <a href="#surfaces" data-section="surfaces">Surfaces</a>
    <a href="#benchmark" data-section="benchmark">Results</a>
    <a href="#evidence" data-section="evidence">Where it pays</a>
    <a href="#loop" data-section="loop">How it works</a>
    <a href="#method" data-section="method">Method</a>
  </nav>
  <div class="top-actions">
    <button class="icon-btn" id="sound-toggle" type="button" aria-pressed="false" aria-label="Enable interface sound" title="Sound off"><svg class="i" aria-hidden="true"><use href="#i-sound"/></svg></button>
    <a class="repo" href="https://github.com/crz-dev/jian" target="_blank" rel="noopener" aria-label="Jian on GitHub"><svg class="i" aria-hidden="true"><use href="#i-github"/></svg><span>GitHub</span><svg class="i i-sm" aria-hidden="true"><use href="#i-arrow-up"/></svg></a>
    <button class="icon-btn menu-btn" id="menu-btn" type="button" aria-expanded="false" aria-controls="mobile-nav" aria-label="Open sections menu"><svg class="i" aria-hidden="true"><use id="menu-icon" href="#i-menu"/></svg></button>
  </div>
  <nav class="mobile-nav" id="mobile-nav" aria-label="Sections" hidden>
    <a href="#overview" data-section="overview">Summary</a>
    <a href="#surfaces" data-section="surfaces">Surfaces</a>
    <a href="#benchmark" data-section="benchmark">Results</a>
    <a href="#evidence" data-section="evidence">Where it pays</a>
    <a href="#loop" data-section="loop">How it works</a>
    <a href="#method" data-section="method">Method</a>
  </nav>
</header>

<main id="top">
  <section class="hero" id="hero">
    <span class="hero-ghost" aria-hidden="true">简</span>
    <div class="wrap hero-grid">
      <div class="hero-main">
        <p class="eyebrow"><span class="eyebrow-dot"></span>JIAN · 简 <span class="eyebrow-dim">/ language benchmark · 2026</span></p>
        <h1><span class="line"><span>A smaller language,</span></span><span class="line"><span>measured <em>honestly</em>.</span></span></h1>
        <p class="lede">Jian is a small, statically checked language for AI-written programs. It checks one readable file, then emits plain Rust. In a 24-task run with DeepSeek V4.1 Flash, Chinese Jian used <strong class="hl" id="hero-lede-tokens">11.4% fewer tokens</strong> than Rust, wrote <strong class="hl" id="hero-lede-output">3.0× fewer output tokens</strong>, and cost an estimated <strong class="hl" id="hero-lede-cost">33.4% less per success</strong>.</p>
        <div class="ledger" aria-label="Chinese Jian versus Rust">
          <div><b id="hero-tokens">−11.4%</b><span>tokens / run</span></div>
          <div><b id="hero-output">3.0×</b><span>less output</span></div>
          <div><b id="hero-cost">−33.4%</b><span>cost / success</span></div>
          <div><b id="hero-pass">93.8%</b><span>first-try pass</span></div>
        </div>
        <div class="hero-actions">
          <a class="btn btn-primary" href="#benchmark">Read the benchmark <svg class="i" aria-hidden="true"><use href="#i-arrow-down"/></svg></a>
          <a class="btn" href="https://github.com/crz-dev/jian" target="_blank" rel="noopener"><svg class="i" aria-hidden="true"><use href="#i-github"/></svg> Source</a>
        </div>
        <p class="hero-meta" id="hero-meta">DeepSeek V4.1 Flash · 24 tasks · 2 seeds · 19 from scratch</p>
      </div>
      <figure class="specimen" aria-label="An eight-line Chinese Jian sample excerpt and the full program's output">
        <figcaption><span>Fig. 01</span><span>8-line excerpt</span></figcaption>
        <pre class="spec-code" id="hero-code" tabindex="0" lang="zh-Hans"></pre>
        <div class="spec-foot"><span>pair.zh.ji → pair.rs</span><b>full · 10 / 4</b></div>
        <img class="seal" id="brand-icon" src="data:image/png;base64,__JIAN_ICON__" alt="Jian seal">
      </figure>
    </div>
    <a class="scroll-cue" href="#overview"><span>01 — the run</span><i aria-hidden="true"></i></a>
  </section>

  <section class="section" id="overview">
    <div class="section-head reveal">
      <div>
        <p class="kicker"><span>01</span> Summary</p>
        <h2>One run, and its limits.</h2>
      </div>
      <p class="section-note" id="overview-note">DeepSeek V4.1 Flash, thinking off, temperature 0. 24 tasks × 2 seeds × 4 surfaces. <span id="count-scratch">19</span> implement tasks start from scratch; <span id="count-debug">3</span> debug and <span id="count-modify">2</span> modify tasks start from the same broken source. Chinese is tuned; English and hybrid are untuned controls; Rust is the baseline.</p>
    </div>
    <div class="kpis reveal" id="kpis"></div>
    <div class="headline-grid">
      <article class="panel reveal feature">
        <div class="feature-top">
          <div>
            <p class="panel-kicker" id="headline-kicker">24 tasks · tokens per run</p>
            <h3 id="headline-copy">Chinese Jian writes fewer output tokens than Rust.</h3>
          </div>
          <span class="stamp">2 seeds</span>
        </div>
        <p id="headline-note"></p>
        <div class="duo-bars" id="core-bars"></div>
        <p class="feature-note" id="headline-foot"></p>
      </article>
      <aside class="panel explain reveal">
        <p class="panel-kicker">Why the output matters</p>
        <h3>Output is the expensive part.</h3>
        <p>Every surface starts from a similar prompt. The gap opens in generated source: Chinese writes less code, and fewer retries follow.</p>
        <dl class="stat-list">
          <div><dt>Output / run</dt><dd><b id="overview-output-zh">99</b> vs <span id="overview-output-rust">296</span></dd></div>
          <div><dt>Input / run</dt><dd><b id="overview-input-zh">1,077</b> vs <span id="overview-input-rust">1,031</span></dd></div>
          <div><dt>Generation / run</dt><dd><b id="overview-gen-zh">4.24s</b> vs <span id="overview-gen-rust">5.25s</span></dd></div>
        </dl>
        <p class="small muted">Cost is estimated from list prices, not a bill.</p>
      </aside>
    </div>
  </section>

  <section class="section" id="surfaces">
    <div class="section-head reveal">
      <div>
        <p class="kicker"><span>02</span> Surfaces</p>
        <h2>Same program, four surfaces.</h2>
      </div>
      <p class="section-note">One lexer, one checker, one IR, one Rust backend. Only keywords and type spellings change; Chinese gets the tuned grammar card.</p>
    </div>
    <div class="surface-tabs reveal" role="tablist" aria-label="Language surfaces" id="surface-tabs"></div>
    <div class="surfaces-grid">
      <article class="panel code-panel reveal" id="example-code-panel" role="tabpanel">
        <div class="code-top">
          <span class="code-file" id="code-file"></span>
          <span class="code-role" id="code-role"></span>
          <div class="code-actions">
            <button class="ghost-btn" id="copy-code" type="button" aria-live="polite"><svg class="i" aria-hidden="true"><use href="#i-copy"/></svg><span>Copy</span></button>
          </div>
        </div>
        <pre class="code" id="example-code" tabindex="0"></pre>
        <div class="runbar">
          <button class="run-btn" id="run-sample" type="button"><svg class="i" aria-hidden="true"><use href="#i-play"/></svg>Show output</button>
          <span class="run-note" id="run-note">pre-recorded output, not a benchmark run</span>
        </div>
        <div class="sample-output" id="sample-output" aria-live="polite"></div>
      </article>
      <aside class="surface-why reveal">
        <p class="panel-kicker">What changes</p>
        <h3 id="surface-title">中文 <span class="role">Chinese · tuned</span></h3>
        <p id="surface-copy">AI-first. Short keywords and compact types, tuned for this model.</p>
        <p class="diff-label" id="diff-label">Rust → Chinese</p>
        <div class="diff-strip" id="diff-strip" aria-label="Keyword differences"></div>
        <div class="surface-facts">
          <div><span>Same compiler</span><b>lex → check → IR → Rust</b></div>
        </div>
        <p class="small muted">The sample is illustrative; benchmark numbers come from the 24-task suite.</p>
      </aside>
    </div>
  </section>

  <section class="section" id="benchmark">
    <div class="section-head reveal">
      <div>
        <p class="kicker"><span>03</span> Results</p>
        <h2>Where the tokens go.</h2>
      </div>
      <p class="section-note">Tokens are prompt plus generated source. Cost is estimated from DeepSeek off-peak list prices, not a bill. Wall time includes <code>rustc</code> and OpenCode startup.</p>
    </div>
    <div class="bench-grid">
      <article class="panel reveal">
        <div class="panel-head">
          <div>
            <p class="panel-kicker" id="surface-kicker">tokens per run · 24 tasks</p>
            <h3>Surface comparison</h3>
          </div>
          <div class="chart-tools">
            <div class="seg" id="metric-seg" role="group" aria-label="Chart metric">
              <button type="button" data-metric="tokens" class="on" aria-pressed="true">Tokens</button>
              <button type="button" data-metric="cost" aria-pressed="false">Cost</button>
              <button type="button" data-metric="time" aria-pressed="false">Wall time</button>
            </div>
            <button class="ghost-btn" id="view-toggle" type="button" aria-pressed="false">Show absolute</button>
          </div>
        </div>
        <p id="surface-sub" class="small">Change versus Rust. Left is fewer.</p>
        <div class="bars" id="surface-bars"></div>
        <div class="bar-axis" id="surface-axis"></div>
        <p class="chart-note" id="coverage-note"></p>
      </article>
      <article class="panel reveal">
        <p class="panel-kicker">Token anatomy</p>
        <h3>Input vs output</h3>
        <p>Input is the prompt, plus a grammar card for Jian; output is generated source. Reasoning is off.</p>
        <div class="output-callout">
          <b id="output-ratio">3.0×</b>
          <span>fewer output tokens than Rust<small id="output-compare">99 vs 296 per run</small></span>
        </div>
        <div class="anatomy" id="anatomy"></div>
        <div class="legend">
          <span><i style="background:#5a554b"></i> input · prompt</span>
          <span><i style="background:var(--cinnabar)"></i> output · generated source</span>
        </div>
      </article>
    </div>
    <article class="panel table-panel reveal">
      <div class="table-head">
        <div>
          <p class="panel-kicker" id="table-kicker">24 tasks · tokens per run</p>
          <h3>Every task, four surfaces.</h3>
          <p>Lowest value in each row is marked. Δ is Chinese minus Rust; negative means Chinese used fewer tokens.</p>
        </div>
        <div class="table-tools">
          <label class="sr-only" for="table-sort">Sort tasks</label>
          <select class="select" id="table-sort">
            <option value="savings">Biggest savings</option>
            <option value="az">Task A–Z</option>
          </select>
          <span class="stamp" id="table-stamp">24 tasks</span>
        </div>
      </div>
      <div class="table-wrap">
        <table id="task-table" role="table"></table>
      </div>
      <p class="small muted" id="table-note"></p>
    </article>
  </section>

  <section class="section" id="evidence">
    <div class="section-head reveal">
      <div>
        <p class="kicker"><span>04</span> Where it pays</p>
        <h2>Output-heavy tasks save. Most short ones don’t.</h2>
      </div>
      <p class="section-note">Chinese wins when generated output dominates. On short tasks, a fixed prompt premium or a single retry can erase the gap. The aggregate is still positive.</p>
    </div>
    <div class="evidence-grid">
      <article class="panel reveal">
        <div class="panel-head">
          <div>
            <p class="panel-kicker">Chinese vs Rust · tokens per run</p>
            <h3>Biggest wins</h3>
          </div>
          <span class="stamp" id="win-stamp">Top 4 of 9 wins</span>
        </div>
        <div class="task-bars" id="task-wins"></div>
        <p class="small" id="win-note"></p>
      </article>
      <article class="panel reveal">
        <p class="panel-kicker">Reality check</p>
        <h3>Where Rust is cheaper.</h3>
        <div class="task-bars" id="task-losses"></div>
        <p class="small" id="loss-note">A retry can cost more than the source saved.</p>
        <p class="insight">The aggregate win comes from the output-heavy tasks above — not from being cheaper on every task.</p>
      </article>
    </div>
  </section>

  <section class="section" id="loop">
    <div class="section-head reveal">
      <div>
        <p class="kicker"><span>05</span> How it works</p>
        <h2>One file in, a binary out.</h2>
      </div>
      <p class="section-note">Jian is a front end for small programs, not a replacement for Rust on large systems. It removes the setup between a prompt and a result.</p>
    </div>
    <div class="pipeline reveal" aria-label="Compilation pipeline">
      <div class="pipe-node"><span class="n">01</span><b>.ji source</b><span>one file, no manifest</span></div>
      <div class="pipe-node"><span class="n">02</span><b>lex + parse</b><span>English, Chinese, hybrid</span></div>
      <div class="pipe-node"><span class="n">03</span><b>type check</b><span>names, types, arity</span></div>
      <div class="pipe-node"><span class="n">04</span><b>canonical IR</b><span>typed S-expression</span></div>
      <div class="pipe-node"><span class="n">05</span><b>Rust</b><span>readable output</span></div>
      <div class="pipe-node"><span class="n">06</span><b>rustc</b><span>cached by source hash</span></div>
    </div>
    <div class="loop-grid">
      <article class="panel reveal">
        <p class="panel-kicker">Agent loop</p>
        <h3>No Cargo step between prompt and binary.</h3>
        <div class="loop-stats">
          <div class="loop-stat"><b>&lt;10 ms</b><span>parse, check and codegen on these programs</span></div>
          <div class="loop-stat"><b>0.3–0.4 s</b><span>fresh program through <code>rustc</code></span></div>
          <div class="loop-stat"><b>0.1–0.2 s</b><span>cached re-run of unchanged source</span></div>
        </div>
        <p class="small" style="margin:16px 0 0">No manifest, no Cargo, no borrow-checker detour just to print a list.</p>
      </article>
      <article class="panel reveal">
        <p class="panel-kicker">Use with an agent</p>
        <h3>Three commands, one card.</h3>
        <p>The model reads a compact grammar card, writes one file, then checks or runs it. A cached run is a process spawn, not a rebuild.</p>
        <div class="term">
          <div><span class="prompt">$</span> <b>jian prompt</b></div>
          <div><span class="prompt">$</span> jian check prog.ji --json</div>
          <div><span class="prompt">$</span> jian run prog.ji --json</div>
        </div>
        <p class="small" style="margin:12px 0 0">On failure, <code>jian check prog.ji --json</code> returns <code>{line,col,message,hint}</code>. The repair loop stays small.</p>
      </article>
    </div>
    <div class="language-row reveal">
      <div>
        <div class="status-label">Works today</div>
        <div class="chips">
          <span class="chip">lists</span><span class="chip">structs</span><span class="chip">maps</span>
          <span class="chip">enums / match</span><span class="chip">generics</span><span class="chip">traits</span>
          <span class="chip">closures</span><span class="chip">methods</span><span class="chip">JSON</span>
          <span class="chip">time</span><span class="chip">imports</span><span class="chip">stdin / files</span>
        </div>
      </div>
      <div>
        <div class="status-label">Not the goal</div>
        <div class="chips">
          <span class="chip no">borrow-checker training</span><span class="chip no">large systems</span>
          <span class="chip no">a Cargo replacement</span><span class="chip no">zero-cost claims</span>
        </div>
      </div>
    </div>
  </section>

  <section class="section" id="method">
    <div class="section-head reveal">
      <div>
        <p class="kicker"><span>06</span> Method</p>
        <h2>How to read this number.</h2>
      </div>
      <p class="section-note">One model, one 24-task suite, two seeds. Treat the gap as a measured signal, not a law.</p>
    </div>
    <div class="method-grid">
      <article class="panel reveal">
        <p class="panel-kicker">Model</p>
        <h3 id="meta-model">DeepSeek V4.1 Flash</h3>
        <p>Thinking off, tools off, temperature 0. The task and grammar card are attached as files; the model cannot read the repository.</p>
        <span class="model-id" id="meta-model-id">opencode-go/deepseek-v4.1-flash#no-think</span>
      </article>
      <article class="panel reveal">
        <p class="panel-kicker">Run</p>
        <h3 id="meta-run">24 tasks · 2 seeds · 4 surfaces</h3>
        <p><span id="meta-runs">192 runs</span> total. <span id="run-scratch">19</span> implement tasks start from scratch; <span id="run-debug">3</span> debug and <span id="run-modify">2</span> modify tasks share a broken starting file. No solution skeletons. Chinese uses a compact card; English and hybrid use generic cards; Rust uses a standard single-file prompt.</p>
      </article>
      <article class="panel reveal">
        <p class="panel-kicker">Caveat</p>
        <h3>Small suite, one model.</h3>
        <p id="caveat-copy"></p>
      </article>
    </div>
    <p class="provenance">Source: <code>docs/benchmarks/v0.3-four-surfaces.jsonl</code> · <span id="prov-summary">192 runs · 24 tasks × 2 seeds × 4 surfaces</span> · generated <span id="generated">n/a</span></p>
    <div class="links reveal">
      <a href="https://github.com/crz-dev/jian" target="_blank" rel="noopener"><svg class="i" aria-hidden="true"><use href="#i-github"/></svg>GitHub</a>
      <a href="https://github.com/crz-dev/jian/blob/main/README.md" target="_blank" rel="noopener">README <svg class="i i-sm" aria-hidden="true"><use href="#i-arrow-up"/></svg></a>
      <a href="https://github.com/crz-dev/jian/blob/main/docs/RESULTS.md" target="_blank" rel="noopener">Full results <svg class="i i-sm" aria-hidden="true"><use href="#i-arrow-up"/></svg></a>
      <a href="https://github.com/crz-dev/jian/blob/main/docs/SPEC.md" target="_blank" rel="noopener">Language spec <svg class="i i-sm" aria-hidden="true"><use href="#i-arrow-up"/></svg></a>
      <a href="https://github.com/crz-dev/jian/blob/main/docs/benchmarks/v0.3-four-surfaces.jsonl" target="_blank" rel="noopener">Raw JSONL <svg class="i i-sm" aria-hidden="true"><use href="#i-arrow-up"/></svg></a>
      <a id="download" download="jian-benchmark.json" href="#"><svg class="i" aria-hidden="true"><use href="#i-download"/></svg>Download data</a>
    </div>
  </section>

  <section class="cta-band">
    <div>
      <p class="kicker"><span>↗</span> Open source</p>
      <h2>Small enough to read. Serious enough to measure.</h2>
    </div>
    <div class="cta-actions">
      <a class="btn btn-primary" href="https://github.com/crz-dev/jian" target="_blank" rel="noopener"><svg class="i" aria-hidden="true"><use href="#i-github"/></svg>Star on GitHub</a>
      <a class="btn" href="https://github.com/crz-dev/jian/blob/main/docs/RESULTS.md" target="_blank" rel="noopener">Read the full results <svg class="i" aria-hidden="true"><use href="#i-arrow-right"/></svg></a>
    </div>
  </section>
</main>

<footer class="foot">
  <span class="foot-left"><span class="mark-mini">简</span>Jian · a small language that compiles to readable Rust</span>
  <span>Generated <span id="generated-foot">n/a</span> · <span id="footer-runs">192</span> runs embedded · self-contained page</span>
</footer>

<script id="jian-data" type="application/json">__JIAN_DATA__</script>

<script>
let META = {};
try {
  META = JSON.parse(document.getElementById("jian-data").textContent);
} catch (err) {
  document.documentElement.classList.add("data-error");
}
const DATA = META.records || [];
const V = {
  zh: { label: "中文", name: "Chinese", role: "AI-first · tuned", note: "tuned", c: "#e0715a" },
  en: { label: "English", name: "English", role: "Human-first · untuned", note: "untuned control", c: "#7a9df5" },
  hy: { label: "Hybrid", name: "Hybrid", role: "Mixed · untuned", note: "untuned control", c: "#c9a15a" },
  rust: { label: "Rust", name: "Rust", role: "Baseline", note: "plain single file", c: "#979184" }
};
const COPY = {
  zh: "AI-first. Short keywords and compact types, tuned for this model.",
  en: "Human-first. Familiar Rust-shaped keywords; untuned control.",
  hy: "Mixed. English structure with Chinese types; untuned control.",
  rust: "Baseline. Plain single-file Rust, same spec, no skeleton."
};
const vmeta = v => V[v] || { label: v, name: v, role: "", note: "", c: "#979184" };
const ALL_TASKS = [...new Set(DATA.map(r => r.task))].sort();
const VARIANTS = [...new Set(DATA.map(r => r.variant))];
const $ = s => document.querySelector(s);
const $$ = s => [...document.querySelectorAll(s)];
const esc = s => String(s).replace(/[&<>"']/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", "\"": "&quot;", "'": "&#39;" }[c]));
const int = n => n == null || !isFinite(n) ? "n/a" : Math.round(n).toLocaleString();
const money = n => n == null || !isFinite(n) ? "n/a" : "$" + Number(n).toFixed(6);
const ms = n => n == null || !isFinite(n) ? "n/a" : (n / 1000).toFixed(2) + "s";
const pct1 = n => n == null || !isFinite(n) ? "n/a" : (n * 100).toFixed(1) + "%";
const signed1 = n => n == null || !isFinite(n) ? "n/a" : (n > 0 ? "+" : n < 0 ? "−" : "") + Math.abs(n).toFixed(1) + "%";
const ratioText = n => n == null || !isFinite(n) ? "n/a" : n.toFixed(1) + "×";
const icon = (id, cls = "i") => `<svg class="${cls}" aria-hidden="true"><use href="#${id}"/></svg>`;
const state = { metric: "tokens", view: "delta", surface: "zh", tableSort: "savings" };

const EXAMPLES = {
  zh: {
    file: "pair.zh.ji",
    cmd: "jian run pair.zh.ji",
    role: "中文 · compact",
    code: `构 Pair { total: 整, count: 整 }\n\n函 求和(xs: [整]) -> 整 {\n  设 t=0\n  逐 x 于 xs { t=t+x }\n  t\n}\n\n函 main() {\n  设 xs=[1,2,3]\n  推(xs,4)\n  设 p=Pair { total: 求和(xs), count: 长(xs) }\n  印 p.total\n  印 p.count\n}`,
    output: "10\n4",
    diff: [["fn", "函"], ["let mut", "设"], ["for x in", "逐 x 于"], ["struct", "构"], ["print", "印"]]
  },
  en: {
    file: "pair.ji",
    cmd: "jian run pair.ji",
    role: "English · conventional",
    code: `struct Pair { total: int, count: int }\n\nfn sum(xs: [int]) -> int {\n  let mut t = 0\n  for x in xs { t = t + x }\n  t\n}\n\nfn main() {\n  let mut xs = [1, 2, 3]\n  push(xs, 4)\n  let p = Pair { total: sum(xs), count: len(xs) }\n  print(p.total)\n  print(p.count)\n}`,
    output: "10\n4",
    diff: [["println!", "print"], ["vec![]", "[]"], ["xs.push()", "push(xs)"], [";", "none"], ["iter().sum()", "sum()"]]
  },
  hy: {
    file: "pair.hy.ji",
    cmd: "jian run pair.hy.ji",
    role: "Hybrid · mixed",
    code: `struct Pair { total: 整, count: 整 }\n\nfn sum(xs: [整]) -> 整 {\n  let mut t = 0\n  for x 于 xs { t = t + x }\n  t\n}\n\nfn main() {\n  let mut xs = [1, 2, 3]\n  push(xs, 4)\n  let p = Pair { total: sum(xs), count: len(xs) }\n  print(p.total)\n  print(p.count)\n}`,
    output: "10\n4",
    diff: [["int", "整"], ["string", "串"], ["for x in", "for x 于"], ["types", "中文类型"]]
  },
  rust: {
    file: "pair.rs",
    cmd: "rustc pair.rs && ./pair",
    role: "Rust · baseline",
    code: `struct Pair { total: i64, count: i64 }\n\nfn main() {\n  let mut xs: Vec<i64> = vec![1, 2, 3];\n  xs.push(4);\n  let p = Pair { total: xs.iter().sum(), count: xs.len() as i64 };\n  println!("{}", p.total);\n  println!("{}", p.count);\n}`,
    output: "10\n4",
    diff: []
  }
};

function rowsFor(variant) { return DATA.filter(r => r.variant === variant); }
function stats(rows) {
  const n = rows.length;
  const successes = rows.filter(r => r.success).length;
  const first = rows.filter(r => r.success && r.attempts === 1).length;
  const input = rows.reduce((a, r) => a + (r.input_tokens || 0), 0);
  const output = rows.reduce((a, r) => a + (r.output_tokens || 0), 0);
  const cost = rows.reduce((a, r) => a + (r.cost_usd || 0), 0);
  const wall = rows.reduce((a, r) => a + (r.elapsed_ms || 0), 0);
  const gen = rows.reduce((a, r) => a + (r.generation_ms || 0), 0);
  return {
    runs: n, successes, first,
    tokens: input + output,
    tokensPerRun: n ? (input + output) / n : null,
    inputPerRun: n ? input / n : null,
    outputPerRun: n ? output / n : null,
    costPerSuccess: successes ? cost / successes : null,
    wallPerRun: n ? wall / n : null,
    genPerRun: n ? gen / n : null,
    pass: n ? successes / n : null,
    pass1: n ? first / n : null
  };
}
function variantStats(v) { return stats(rowsFor(v)); }
function baseline() { return variantStats("rust"); }
function pctChange(a, b) { return a == null || b == null || b === 0 ? null : (a - b) / b * 100; }
function outputRatio(zh, rust) { return !zh.outputPerRun || !rust.outputPerRun ? null : rust.outputPerRun / zh.outputPerRun; }
function cheaperCount() {
  return ALL_TASKS.filter(t => {
    const z = stats(DATA.filter(r => r.task === t && r.variant === "zh")).tokensPerRun;
    const r = stats(DATA.filter(r => r.task === t && r.variant === "rust")).tokensPerRun;
    return z != null && r != null && z < r;
  }).length;
}
function taskAgg() {
  return ALL_TASKS.map(task => {
    const zh = stats(DATA.filter(r => r.task === task && r.variant === "zh"));
    const rust = stats(DATA.filter(r => r.task === task && r.variant === "rust"));
    const d = pctChange(zh.tokensPerRun, rust.tokensPerRun);
    const kindRow = DATA.find(r => r.task === task);
    return {
      task,
      kind: kindRow ? kindRow.kind : "task",
      zh,
      rust,
      d,
      dTok: zh.tokensPerRun == null || rust.tokensPerRun == null ? null : zh.tokensPerRun - rust.tokensPerRun,
      outRatio: outputRatio(zh, rust),
      zhRetry: DATA.some(r => r.task === task && r.variant === "zh" && r.attempts > 1),
      rustRetry: DATA.some(r => r.task === task && r.variant === "rust" && r.attempts > 1)
    };
  }).filter(x => x.d != null);
}
function kindCounts() {
  const counts = {};
  ALL_TASKS.forEach(task => {
    const row = DATA.find(r => r.task === task);
    const kind = row ? row.kind : "task";
    counts[kind] = (counts[kind] || 0) + 1;
  });
  return counts;
}
function seedCount() {
  return ALL_TASKS.length && VARIANTS.length ? DATA.length / (ALL_TASKS.length * VARIANTS.length) : 1;
}
function seedLabel() {
  const seeds = seedCount();
  return seeds === 1 ? "1 seed" : `${seeds.toFixed(seeds % 1 ? 1 : 0)} seeds`;
}
function friendlyModel() {
  const raw = META.model || "unknown model";
  return /deepseek-v4\.1/i.test(raw) ? "DeepSeek V4.1 Flash" : raw.replace(/^.*\//, "").replace(/#.*$/, "");
}

function formatValue(v, fmt) {
  if (v == null || !isFinite(v)) return "n/a";
  if (fmt === "pct1") return (Math.round(v * 1000) / 10) + "%";
  if (fmt === "signed1") return (v > 0 ? "+" : v < 0 ? "−" : "") + Math.abs(v).toFixed(1) + "%";
  if (fmt === "ratio") return Math.abs(v).toFixed(1) + "×";
  if (fmt === "money") return "$" + Number(v).toFixed(6);
  return Math.round(v).toLocaleString();
}
function setText(sel, text) { const el = $(sel); if (el) el.textContent = text; }
function setHTML(sel, html) { const el = $(sel); if (el) el.innerHTML = html; }

function renderHero() {
  const zh = variantStats("zh");
  const rust = baseline();
  const d = pctChange(zh.tokensPerRun, rust.tokensPerRun);
  const out = outputRatio(zh, rust);
  const costD = pctChange(zh.costPerSuccess, rust.costPerSuccess);
  if (d == null) return;
  setText("#hero-tokens", signed1(d));
  setText("#hero-output", out == null ? "n/a" : ratioText(out));
  setText("#hero-cost", signed1(costD));
  setText("#hero-pass", pct1(zh.pass1));
  const counts = kindCounts();
  setText("#hero-meta", `${friendlyModel()} · ${ALL_TASKS.length} tasks · ${seedLabel()} · ${counts.implement || 0} from scratch`);
  setHTML("#hero-lede-tokens", `${Math.abs(d).toFixed(1)}% ${d <= 0 ? "fewer" : "more"} tokens`);
  setHTML("#hero-lede-output", out == null ? "output data unavailable" : out >= 1 ? `${ratioText(out)} fewer output tokens` : `${ratioText(1 / out)} more output tokens`);
  setHTML("#hero-lede-cost", `${Math.abs(costD).toFixed(1)}% ${costD <= 0 ? "less" : "more"} per success`);
}

function renderKpis() {
  const zh = variantStats("zh");
  const rust = baseline();
  const d = pctChange(zh.tokensPerRun, rust.tokensPerRun);
  const out = outputRatio(zh, rust);
  const costD = pctChange(zh.costPerSuccess, rust.costPerSuccess);
  const cards = [
    {
      k: "First-try pass · Chinese",
      v: zh.pass1,
      f: "pct1",
      s: `${zh.first}/${zh.runs} runs · Rust ${pct1(rust.pass1)}`,
      c: "var(--pine)",
      cls: zh.pass1 != null && rust.pass1 != null && zh.pass1 >= rust.pass1 ? "good" : "bad"
    },
    {
      k: "Tokens / run · Chinese vs Rust",
      v: d,
      f: "signed1",
      s: `${int(zh.tokensPerRun)} vs ${int(rust.tokensPerRun)} · lower is better`,
      c: "var(--cinnabar)",
      cls: d != null && d <= 0 ? "good" : "bad"
    },
    {
      k: "Output tokens / run",
      v: out,
      f: "ratio",
      s: `${int(zh.outputPerRun)} vs ${int(rust.outputPerRun)} · ${out == null ? "n/a" : out >= 1 ? ratioText(out) + " smaller" : ratioText(1 / out) + " larger"}`,
      c: "var(--blue)",
      cls: out != null && out >= 1 ? "good" : "bad"
    },
    {
      k: "Cost / success · Chinese",
      v: zh.costPerSuccess,
      f: "money",
      s: `Rust ${money(rust.costPerSuccess)} · ${costD == null ? "n/a" : Math.abs(costD).toFixed(1) + "% " + (costD <= 0 ? "below" : "above")}`,
      c: "var(--ochre)",
      cls: costD != null && costD <= 0 ? "good" : "bad"
    }
  ];
  setHTML("#kpis", cards.map(c => `
    <article class="kpi" style="--c:${c.c}">
      <div class="kpi-k">${esc(c.k)}</div>
      <b class="kpi-value ${c.cls}">${esc(formatValue(c.v, c.f))}</b>
      <div class="kpi-s">${c.s}</div>
    </article>`).join(""));
}

function renderHeadline() {
  const zh = variantStats("zh");
  const rust = baseline();
  const d = pctChange(zh.tokensPerRun, rust.tokensPerRun);
  const out = outputRatio(zh, rust);
  const genD = pctChange(zh.genPerRun, rust.genPerRun);
  const inputD = pctChange(zh.inputPerRun, rust.inputPerRun);
  setText("#headline-kicker", `${ALL_TASKS.length} tasks · tokens per run`);
  if (d == null) {
    setText("#headline-copy", "No Chinese baseline in this record.");
    setText("#headline-note", "");
    setText("#headline-foot", "");
    setHTML("#core-bars", `<div class="empty">No comparison data.</div>`);
    return;
  }
  const outPhrase = out == null ? "output data" : out >= 1 ? `${ratioText(out)} fewer output tokens` : `${ratioText(1 / out)} more output tokens`;
  setHTML("#headline-copy", d <= 0
    ? `Chinese Jian writes <span class="hl">${outPhrase}</span> than plain Rust — and <span class="hl">${Math.abs(d).toFixed(1)}% fewer tokens</span> overall.`
    : `Chinese Jian writes <span class="hl">${outPhrase}</span> than plain Rust, but <span class="warn">${Math.abs(d).toFixed(1)}% more tokens</span> overall in this record.`);
  setHTML("#headline-note", `Output is <b>${int(zh.outputPerRun)}</b> vs <b>${int(rust.outputPerRun)}</b> tokens per run. Input is ${inputD <= 0 ? "lower" : "higher"} by <b>${Math.abs(inputD).toFixed(1)}%</b> (${int(zh.inputPerRun)} vs ${int(rust.inputPerRun)}), so the saving comes from generated source, not the prompt.`);
  setHTML("#headline-foot", `Chinese and Rust each passed <b>${zh.successes}/${zh.runs}</b> final runs. Model generation was <b>${Math.abs(genD).toFixed(1)}%</b> ${genD <= 0 ? "faster" : "slower"}. Lower is better.`);
  const max = Math.max(zh.tokensPerRun || 0, rust.tokensPerRun || 0, 1);
  setHTML("#core-bars", [
    { id: "zh", s: zh },
    { id: "rust", s: rust }
  ].map(x => `
    <div class="duo-row">
      <div class="duo-label" style="--c:${vmeta(x.id).c}"><i></i>${esc(vmeta(x.id).label)}</div>
      <div class="duo-track"><div class="duo-fill" style="width:${x.s.tokensPerRun / max * 100}%;--c:${vmeta(x.id).c}"></div></div>
      <div class="duo-value"><b>${int(x.s.tokensPerRun)}</b> tok/run</div>
    </div>`).join(""));
  setText("#overview-output-zh", int(zh.outputPerRun));
  setText("#overview-output-rust", int(rust.outputPerRun));
  setText("#overview-input-zh", int(zh.inputPerRun));
  setText("#overview-input-rust", int(rust.inputPerRun));
  setText("#overview-gen-zh", ms(zh.genPerRun));
  setText("#overview-gen-rust", ms(rust.genPerRun));
  replayFills($("#core-bars"));
}

function renderSurfaceTabs() {
  const order = ["zh", "en", "hy", "rust"];
  setHTML("#surface-tabs", order.map((id, i) => {
    const m = vmeta(id);
    return `<button class="surface-tab" type="button" role="tab" id="tab-${id}" aria-controls="example-code-panel" data-surface="${id}" aria-selected="${state.surface === id}" tabindex="${state.surface === id ? 0 : -1}" style="--c:${m.c}">
      <span class="num">0${i + 1}</span>
      <strong${id === "zh" ? ' lang="zh-Hans"' : ""}>${esc(m.label)}</strong>
      <span class="role">${esc(m.role)}</span>
      <small>${esc(COPY[id] || m.note)}</small>
    </button>`;
  }).join(""));
}
function selectSurface(id) {
  if (!EXAMPLES[id]) return;
  state.surface = id;
  $$("[data-surface]").forEach(btn => {
    const on = btn.dataset.surface === id;
    btn.setAttribute("aria-selected", String(on));
    btn.tabIndex = on ? 0 : -1;
  });
  renderExample();
  ping(540);
}

function highlight(code) {
  const kw = new Set(["fn", "struct", "let", "mut", "if", "else", "while", "for", "in", "return", "break", "continue", "true", "false", "print", "函", "构", "令", "变", "若", "否则", "当", "逐", "于", "返", "停", "续", "真", "假", "印", "设"]);
  const ty = new Set(["int", "bool", "string", "整", "布", "串"]);
  return code.split("\n").map(line => {
    const m = line.match(/^(\s*)(\/\/|#)(.*)$/);
    if (m) return m[1] + `<span class="com">${esc(m[2] + m[3])}</span>`;
    let out = esc(line);
    out = out.replace(/(&quot;.*?&quot;)|([A-Za-z_][A-Za-z0-9_]*|\p{Script=Han}+)|(\d+)/gu, (all, str, word, num) => {
      if (str) return `<span class="str">${str}</span>`;
      if (num) return `<span class="num">${num}</span>`;
      if (kw.has(word)) return `<span class="kw">${word}</span>`;
      if (ty.has(word)) return `<span class="ty">${word}</span>`;
      if (/^[A-Z]/.test(word)) return `<span class="ty">${word}</span>`;
      return word;
    });
    return out;
  }).join("\n");
}

function renderExample() {
  const x = EXAMPLES[state.surface];
  const m = vmeta(state.surface);
  setHTML("#code-file", `<i style="--c:${m.c}"></i><span>${esc(x.file)}</span>`);
  setText("#code-role", x.role);
  setHTML("#example-code", highlight(x.code));
  const codeEl = $("#example-code");
  if (codeEl) codeEl.setAttribute("lang", state.surface === "rust" ? "rust" : state.surface === "en" ? "en" : "zh-Hans");
  const panel = $("#example-code-panel");
  if (panel) panel.setAttribute("aria-labelledby", "tab-" + state.surface);
  setHTML("#surface-title", `<span${state.surface === "zh" ? ' lang="zh-Hans"' : ""}>${esc(m.label)}</span> <span class="role">${esc(m.role)}</span>`);
  setText("#surface-copy", COPY[state.surface] || m.note);
  setText("#diff-label", state.surface === "rust" ? "Baseline" : `Rust → ${m.label}`);
  setHTML("#diff-strip", x.diff.length
    ? x.diff.map(([a, b]) => `<span class="diff-chip"><i>${esc(a)}</i><b>${esc(b)}</b></span>`).join("")
    : `<span class="diff-chip"><i>baseline</i><b>plain Rust</b></span>`);
  const out = $("#sample-output");
  out.classList.remove("on");
  out.innerHTML = "";
  setText("#run-note", "pre-recorded output, not a benchmark run");
}

function renderSurfaceBars() {
  const base = baseline();
  const value = s => state.metric === "tokens" ? s.tokensPerRun : state.metric === "cost" ? s.costPerSuccess : s.wallPerRun;
  const label = state.metric === "tokens" ? "tokens per run" : state.metric === "cost" ? "cost per success" : "wall time per run";
  const baseVal = value(base);
  const rows = VARIANTS.map(v => ({ v, s: variantStats(v) })).filter(x => value(x.s) != null);
  setText("#surface-kicker", `${label} · ${ALL_TASKS.length} tasks`);
  setText("#surface-sub", state.view === "delta"
    ? `Change versus Rust. Left is ${state.metric === "time" ? "faster" : state.metric === "cost" ? "cheaper" : "fewer"}.`
    : `Absolute ${label}. Lower is better.`);
  setText("#view-toggle", state.view === "delta" ? "Show absolute" : "Show delta");
  $("#view-toggle").setAttribute("aria-pressed", String(state.view === "absolute"));
  if (!rows.length) {
    setHTML("#surface-bars", `<div class="empty">No runs match this record.</div>`);
    setHTML("#surface-axis", "");
    return;
  }
  if (state.view === "delta" && baseVal) {
    const scale = Math.max(5, Math.ceil(Math.max(1, ...rows.map(x => Math.abs(pctChange(value(x.s), baseVal) || 0))) / 5) * 5);
    setHTML("#surface-axis", `<span>−${scale}%</span><span>Rust</span><span>+${scale}%</span>`);
    setHTML("#surface-bars", rows.map(x => {
      const v = value(x.s);
      const d = pctChange(v, baseVal);
      const w = Math.min(50, Math.abs(d || 0) / scale * 50);
      const cls = x.v === "rust" || d == null ? "" : d <= 0 ? "good" : "bad";
      const abs = state.metric === "tokens" ? int(v) : state.metric === "cost" ? money(v) : ms(v);
      return `<div class="bar-row">
        <div class="bar-label" style="--c:${vmeta(x.v).c}"><i></i><b>${esc(vmeta(x.v).label)}</b><small>${esc(vmeta(x.v).note)}</small></div>
        <div class="bar-track"><span class="mid"></span>${x.v !== "rust" && d != null ? `<span class="bar-fill ${d < 0 ? "neg" : "pos"}" style="width:${w}%;--c:${vmeta(x.v).c}"></span>` : ""}</div>
        <div class="bar-value ${cls}"><b>${x.v === "rust" ? "baseline" : d == null ? "n/a" : signed1(d)}</b><small>${abs}</small></div>
      </div>`;
    }).join(""));
  } else {
    const max = Math.max(...rows.map(x => value(x.s)), state.metric === "cost" ? 0.000001 : 1);
    const axisMax = state.metric === "tokens" ? int(max) : state.metric === "cost" ? money(max) : ms(max);
    setHTML("#surface-axis", `<span>0</span><span>${label}</span><span>${axisMax}</span>`);
    setHTML("#surface-bars", rows.map(x => {
      const v = value(x.s);
      const abs = state.metric === "tokens" ? int(v) : state.metric === "cost" ? money(v) : ms(v);
      const unit = state.metric === "tokens" ? "tokens/run" : state.metric === "cost" ? "per success" : "wall/run";
      return `<div class="bar-row">
        <div class="bar-label" style="--c:${vmeta(x.v).c}"><i></i><b>${esc(vmeta(x.v).label)}</b><small>${esc(vmeta(x.v).note)}</small></div>
        <div class="bar-track"><span class="bar-fill abs" style="width:${v / max * 100}%;--c:${vmeta(x.v).c}"></span></div>
        <div class="bar-value"><b>${abs}</b><small>${unit}</small></div>
      </div>`;
    }).join(""));
  }
  const barsEl = $("#surface-bars");
  if (barsEl) {
    barsEl.setAttribute("role", "img");
    barsEl.setAttribute("aria-label", `${label} by surface versus Rust: ` + rows.map(x => {
      const v = value(x.s);
      const abs = state.metric === "tokens" ? int(v) : state.metric === "cost" ? money(v) : ms(v);
      return `${vmeta(x.v).label} ${abs}`;
    }).join(", "));
  }
  const cheaper = cheaperCount();
  setHTML("#coverage-note", state.metric === "tokens"
    ? `Chinese is cheaper on <b>${cheaper}</b> of ${ALL_TASKS.length} tasks. A few output-heavy tasks drive the aggregate.`
    : state.metric === "cost"
      ? `Estimated cost per successful run. Chinese ${money(variantStats("zh").costPerSuccess)} vs Rust ${money(base.costPerSuccess)}.`
      : `Wall time includes <code>rustc</code> and OpenCode startup. Lower is better.`);
  replayFills($("#surface-bars"));
}

function renderAnatomy() {
  const rows = VARIANTS.map(v => ({ v, s: variantStats(v) })).filter(x => x.s.inputPerRun != null);
  const max = Math.max(...rows.map(x => x.s.inputPerRun + x.s.outputPerRun), 1);
  const zh = variantStats("zh");
  const rust = baseline();
  const out = outputRatio(zh, rust);
  setText("#output-ratio", out == null ? "n/a" : ratioText(out));
  setText("#output-compare", `${int(zh.outputPerRun)} vs ${int(rust.outputPerRun)} per run`);
  setHTML("#anatomy", rows.map(x => `
    <div class="anatomy-row">
      <div class="anatomy-label" style="--c:${vmeta(x.v).c}"><i></i>${esc(vmeta(x.v).label)}</div>
      <div class="anatomy-track"><div class="anatomy-in" style="width:${x.s.inputPerRun / max * 100}%"></div><div class="anatomy-out" style="width:${x.s.outputPerRun / max * 100}%"></div></div>
      <div class="anatomy-total"><b>${int(x.s.tokensPerRun)}</b><small>${int(x.s.inputPerRun)} in · ${int(x.s.outputPerRun)} out</small></div>
    </div>`).join(""));
  const anatomyEl = $("#anatomy");
  if (anatomyEl) {
    anatomyEl.setAttribute("role", "img");
    anatomyEl.setAttribute("aria-label", "Tokens per run by surface. " + rows.map(x => `${vmeta(x.v).label}: ${int(x.s.inputPerRun)} input and ${int(x.s.outputPerRun)} output`).join("; "));
  }
  replayFills($("#anatomy"));
}

function renderTable() {
  const active = VARIANTS;
  const tasks = ALL_TASKS;
  const rows = tasks.map(task => {
    const s = {};
    active.forEach(v => { s[v] = stats(DATA.filter(r => r.task === task && r.variant === v)); });
    const kindRow = DATA.find(r => r.task === task);
    const zh = s.zh, rust = s.rust;
    return {
      task,
      kind: kindRow ? kindRow.kind : "",
      s,
      d: zh && rust ? pctChange(zh.tokensPerRun, rust.tokensPerRun) : null,
      dTok: zh && rust && zh.tokensPerRun != null && rust.tokensPerRun != null ? zh.tokensPerRun - rust.tokensPerRun : null
    };
  }).filter(x => active.some(v => x.s[v].tokensPerRun != null));
  rows.sort((a, b) => state.tableSort === "az" ? a.task.localeCompare(b.task) : (a.d == null ? 1e9 : a.d) - (b.d == null ? 1e9 : b.d));
  setText("#table-kicker", `${tasks.length} tasks · tokens per run`);
  setText("#table-stamp", `${tasks.length} tasks`);
  const head = `<caption class="sr-only">Tokens per run for every task. The lowest value in each row is marked; delta is Chinese minus Rust.</caption><thead role="rowgroup"><tr role="row"><th scope="col" role="columnheader">Task</th>${active.map(v => `<th scope="col" role="columnheader">${esc(vmeta(v).label)}<small>tok/run</small></th>`).join("")}<th scope="col" role="columnheader">&Delta; 中文 / Rust<small>tokens/run</small></th></tr></thead>`;
  const body = rows.map(x => {
    const values = active.map(v => x.s[v].tokensPerRun).filter(v => v != null);
    const best = values.length ? Math.min(...values) : null;
    const cells = active.map(v => {
      const val = x.s[v].tokensPerRun;
      const isBest = val != null && val === best;
      const label = `${vmeta(v).label}: ${int(val)} tokens per run${isBest ? ", lowest in this row" : ""}`;
      return `<td role="cell" data-label="${esc(vmeta(v).label)}" aria-label="${esc(label)}" class="${isBest ? "best" : ""}"${isBest ? ' title="Lowest in this row"' : ""}><b>${int(val)}</b></td>`;
    }).join("");
    const tokSign = x.dTok == null ? "" : x.dTok > 0 ? "+" : x.dTok < 0 ? "−" : "";
    const deltaLabel = x.d == null ? "No delta" : `Chinese minus Rust: ${signed1(x.d)}, ${tokSign}${int(Math.abs(x.dTok))} tokens per run`;
    return `<tr role="row"><td role="cell"><span class="task-cell"><b>${esc(x.task)}</b><small>${esc(x.kind)}</small></span></td>${cells}<td role="cell" data-label="Δ 中文 / Rust" aria-label="${esc(deltaLabel)}" class="delta ${x.d == null ? "flat" : x.d <= 0 ? "good" : "bad"}">${x.d == null ? "n/a" : `<b>${signed1(x.d)}</b><small>${tokSign}${int(Math.abs(x.dTok))} tok</small>`}</td></tr>`;
  }).join("");
  setHTML("#task-table", head + `<tbody role="rowgroup">${body}</tbody>`);
  const passLine = VARIANTS.map(v => {
    const s = variantStats(v);
    return `${vmeta(v).label} ${s.successes}/${s.runs} (${pct1(s.pass1)} first try)`;
  }).join(" · ");
  setHTML("#table-note", `Final pass: ${passLine}.`);
}

function renderEvidence() {
  const rows = taskAgg();
  const wins = rows.filter(x => x.d < 0).sort((a, b) => a.d - b.d).slice(0, 4);
  const losses = rows.filter(x => x.d > 0).sort((a, b) => b.d - a.d).slice(0, 4);
  const maxWin = Math.max(1, ...wins.map(x => Math.abs(x.d)));
  const maxLoss = Math.max(1, ...losses.map(x => Math.abs(x.d)));
  const row = (x, max, loss) => {
    const out = x.outRatio == null ? "" : x.outRatio >= 1.15 ? `${ratioText(x.outRatio)} less output` : x.outRatio <= 0.87 ? `${ratioText(1 / x.outRatio)} more output` : "";
    return `<div class="task-row ${loss ? "loss" : ""}" style="--c:${loss ? vmeta("rust").c : vmeta("zh").c}">
      <div class="task-name"><b>${esc(x.task)}</b><small>${esc(x.kind)}${out ? ` · ${esc(out)}` : ""}</small></div>
      <div class="task-track"><span class="task-fill" style="width:${Math.min(100, Math.abs(x.d) / max * 100)}%"></span></div>
      <div class="task-val"><b>${signed1(x.d)}</b><small>${int(x.zh.tokensPerRun)} vs ${int(x.rust.tokensPerRun)} tok</small></div>
    </div>`;
  };
  setHTML("#task-wins", wins.map(x => row(x, maxWin, false)).join(""));
  setHTML("#task-losses", losses.map(x => row(x, maxLoss, true)).join(""));
  const winCount = rows.filter(x => x.d < 0).length;
  setText("#win-stamp", `Top ${wins.length} of ${winCount} wins`);
  const rustRetries = wins.filter(x => x.rustRetry).length;
  const zhRetries = wins.filter(x => x.zhRetry).length;
  setHTML("#win-note", `Rust needed a second attempt on <b>${rustRetries}</b> of these ${wins.length}; Chinese needed ${zhRetries ? `<b>${zhRetries}</b>` : "none"} on these ${wins.length}.`);
  setHTML("#loss-note", `A retry can cost more than the source saved.`);
  replayFills($("#task-wins"));
  replayFills($("#task-losses"));
}

function renderMethod() {
  const raw = META.model || "unknown model";
  const seedText = seedLabel();
  const counts = kindCounts();
  setText("#meta-model", friendlyModel());
  setText("#meta-model-id", raw);
  setText("#meta-run", `${ALL_TASKS.length} tasks · ${seedText} · ${VARIANTS.length} surfaces`);
  setText("#meta-runs", `${DATA.length} runs`);
  setText("#footer-runs", String(DATA.length));
  setText("#count-scratch", String(counts.implement || 0));
  setText("#count-debug", String(counts.debug || 0));
  setText("#count-modify", String(counts.modify || 0));
  setText("#run-scratch", String(counts.implement || 0));
  setText("#run-debug", String(counts.debug || 0));
  setText("#run-modify", String(counts.modify || 0));
  setHTML("#overview-note", `${esc(friendlyModel())}, thinking off, temperature 0. ${ALL_TASKS.length} tasks × ${seedText} × ${VARIANTS.length} surfaces. ${counts.implement || 0} implement tasks start from scratch; ${counts.debug || 0} debug and ${counts.modify || 0} modify tasks start from the same broken source. Chinese is tuned; English and hybrid are untuned controls; Rust is the baseline.`);
  setText("#prov-summary", `${DATA.length} runs · ${ALL_TASKS.length} tasks × ${seedText} × ${VARIANTS.length} surfaces`);
  const zh = variantStats("zh");
  const rust = baseline();
  const d = pctChange(zh.tokensPerRun, rust.tokensPerRun);
  const out = outputRatio(zh, rust);
  const costD = pctChange(zh.costPerSuccess, rust.costPerSuccess);
  const inputD = pctChange(zh.inputPerRun, rust.inputPerRun);
  const cheaper = cheaperCount();
  if (d != null) {
    setHTML("#caveat-copy", `Chinese vs Rust: <span class="hl">${Math.abs(d).toFixed(1)}% ${d <= 0 ? "fewer" : "more"} tokens</span>, <span class="hl">${out == null ? "n/a" : out >= 1 ? ratioText(out) + " fewer" : ratioText(1 / out) + " more"} output tokens</span>, <span class="hl">${Math.abs(costD).toFixed(1)}% ${costD <= 0 ? "less" : "more"} cost per success</span>. Input was ${signed1(inputD)}. Short tasks can favor Rust; <b>${cheaper}</b> of ${ALL_TASKS.length} were cheaper in Chinese.`);
  } else {
    setText("#caveat-copy", "The gap is in output tokens and reliability, not raw input. Read it as one suite, not a universal verdict.");
  }
  const generated = META.generated ? new Date(META.generated * 1000).toLocaleString() : "n/a";
  setText("#generated", generated);
  setText("#generated-foot", generated);
}

function replayFills(root) {
  if (!root || !root.closest(".reveal.in")) return;
  const els = root.querySelectorAll(".duo-fill,.bar-fill,.anatomy-in,.anatomy-out,.task-fill");
  if (!els.length) return;
  els.forEach(el => { el.style.transition = "none"; el.style.transform = "scaleX(0)"; });
  requestAnimationFrame(() => {
    els.forEach(el => { el.style.transition = ""; el.style.transform = ""; });
  });
}

let soundOn = false;
let audioCtx = null;
function ping(freq = 620, dur = .05, vol = .025) {
  if (!soundOn) return;
  try {
    audioCtx = audioCtx || new (window.AudioContext || window.webkitAudioContext)();
    if (audioCtx.state === "suspended") audioCtx.resume();
    const o = audioCtx.createOscillator();
    const g = audioCtx.createGain();
    o.type = "sine";
    o.frequency.value = freq;
    g.gain.setValueAtTime(vol, audioCtx.currentTime);
    g.gain.exponentialRampToValueAtTime(.0001, audioCtx.currentTime + dur);
    o.connect(g);
    g.connect(audioCtx.destination);
    o.start();
    o.stop(audioCtx.currentTime + dur);
  } catch {}
}
function applySound(on) {
  soundOn = on;
  const b = $("#sound-toggle");
  if (b) {
    b.setAttribute("aria-pressed", String(on));
    b.title = on ? "Sound on" : "Sound off";
    b.setAttribute("aria-label", on ? "Disable interface sound" : "Enable interface sound");
  }
  try { localStorage.setItem("jian:sound", on ? "1" : "0"); } catch {}
}
function initSound() {
  let saved = false;
  try { saved = localStorage.getItem("jian:sound") === "1"; } catch {}
  applySound(saved);
  $("#sound-toggle")?.addEventListener("click", () => {
    const on = !soundOn;
    applySound(on);
    if (on) ping(880, .06, .03);
  });
}

function setMenu(open) {
  const menu = $("#mobile-nav");
  const btn = $("#menu-btn");
  const ico = $("#menu-icon");
  if (!menu || !btn) return;
  menu.hidden = !open;
  btn.setAttribute("aria-expanded", String(open));
  ico?.setAttribute("href", open ? "#i-close" : "#i-menu");
}
function initMenu() {
  $("#menu-btn")?.addEventListener("click", () => {
    const open = $("#mobile-nav").hidden;
    setMenu(open);
    ping(open ? 660 : 440);
  });
  $$("#mobile-nav a").forEach(a => a.addEventListener("click", () => setMenu(false)));
  document.addEventListener("click", e => {
    const menu = $("#mobile-nav");
    const btn = $("#menu-btn");
    if (menu && btn && !menu.hidden && !menu.contains(e.target) && !btn.contains(e.target)) setMenu(false);
  });
  document.addEventListener("keydown", e => {
    if (e.key === "Escape" && !$("#mobile-nav").hidden) { setMenu(false); $("#menu-btn").focus(); }
  });
}

function initControls() {
  $("#surface-tabs").addEventListener("click", e => {
    const btn = e.target.closest("[data-surface]");
    if (btn) selectSurface(btn.dataset.surface);
  });
  $("#surface-tabs").addEventListener("keydown", e => {
    const tabs = $$("[data-surface]");
    const i = tabs.indexOf(document.activeElement);
    if (i < 0) return;
    let j = i;
    if (e.key === "ArrowRight" || e.key === "ArrowDown") j = (i + 1) % tabs.length;
    else if (e.key === "ArrowLeft" || e.key === "ArrowUp") j = (i - 1 + tabs.length) % tabs.length;
    else if (e.key === "Home") j = 0;
    else if (e.key === "End") j = tabs.length - 1;
    else return;
    e.preventDefault();
    tabs[j].focus();
    selectSurface(tabs[j].dataset.surface);
  });
  $$("[data-metric]").forEach(btn => btn.addEventListener("click", () => {
    state.metric = btn.dataset.metric;
    $$("[data-metric]").forEach(b => {
      b.classList.toggle("on", b === btn);
      b.setAttribute("aria-pressed", String(b === btn));
    });
    renderSurfaceBars();
    ping(520);
  }));
  $("#view-toggle").addEventListener("click", () => {
    state.view = state.view === "delta" ? "absolute" : "delta";
    renderSurfaceBars();
    ping(500);
  });
  $("#table-sort").addEventListener("change", e => {
    state.tableSort = e.target.value;
    renderTable();
    ping(500);
  });
  $("#copy-code").addEventListener("click", async () => {
    const btn = $("#copy-code");
    const text = EXAMPLES[state.surface].code;
    let copied = false;
    try {
      await navigator.clipboard.writeText(text);
      copied = true;
    } catch {
      try {
        const ta = document.createElement("textarea");
        ta.value = text;
        ta.setAttribute("readonly", "");
        ta.style.position = "fixed";
        ta.style.top = "-1000px";
        document.body.appendChild(ta);
        ta.select();
        copied = document.execCommand("copy");
        ta.remove();
      } catch {}
    }
    if (copied) {
      btn.innerHTML = icon("i-check") + "<span>Copied</span>";
      btn.classList.add("copied");
      ping(880, .06, .03);
    } else {
      btn.innerHTML = "<span>Copy failed</span>";
      ping(220, .08, .03);
    }
    setTimeout(() => {
      btn.innerHTML = icon("i-copy") + "<span>Copy</span>";
      btn.classList.remove("copied");
    }, 1600);
  });
  $("#run-sample").addEventListener("click", () => {
    const out = $("#sample-output");
    const x = EXAMPLES[state.surface];
    out.classList.add("on");
    out.innerHTML = `<span class="dim">$ ${esc(x.cmd)}</span><br><span class="out">${esc(x.output).replace(/\n/g, "<br>")}</span>`;
    setText("#run-note", "sample output from the checked-in example · not executed in your browser");
    ping(660, .06, .03);
  });
}

function initScroll() {
  const bar = $("#progress-bar");
  const topbar = $("#topbar");
  const sections = $$("main section[id]");
  const links = $$("[data-section]");
  function onScroll() {
    const max = document.documentElement.scrollHeight - innerHeight;
    bar.style.width = (max > 0 ? Math.min(100, scrollY / max * 100) : 0) + "%";
    topbar.classList.toggle("scrolled", scrollY > 24);
    let current = "";
    for (const s of sections) if (s.getBoundingClientRect().top < innerHeight * .38) current = s.id;
    links.forEach(a => {
      if (a.dataset.section === current) a.setAttribute("aria-current", "true");
      else a.removeAttribute("aria-current");
    });
  }
  addEventListener("scroll", onScroll, { passive: true });
  onScroll();
  const io = new IntersectionObserver(entries => {
    entries.forEach(e => { if (e.isIntersecting) { e.target.classList.add("in"); io.unobserve(e.target); } });
  }, { threshold: .12, rootMargin: "0px 0px -8% 0px" });
  let i = 0;
  $$(".reveal:not(.in)").forEach(el => {
    el.style.transitionDelay = `${(i++ % 3) * 55}ms`;
    io.observe(el);
  });
}

function initHeroCode() {
  const el = $("#hero-code");
  if (el) el.innerHTML = highlight(EXAMPLES.zh.code.split("\n").slice(0, 8).join("\n"));
}

function renderAll() {
  renderHero();
  renderKpis();
  renderHeadline();
  renderSurfaceBars();
  renderAnatomy();
  renderTable();
  renderEvidence();
  renderMethod();
}

function init() {
  const iconEl = $("#brand-icon");
  if (iconEl) $("#favicon").href = iconEl.src;
  try {
    const blob = new Blob([JSON.stringify(META, null, 2)], { type: "application/json" });
    $("#download").href = URL.createObjectURL(blob);
  } catch {}
  renderSurfaceTabs();
  renderExample();
  initHeroCode();
  initSound();
  initMenu();
  initControls();
  renderAll();
  initScroll();
}
init();

</script>
</body>
</html>
"####;

#[cfg(test)]
mod tests {
    use super::*;

    fn record() -> Record {
        Record {
            task: "demo</script>".to_string(),
            kind: "implement".to_string(),
            variant: "en".to_string(),
            run: 1,
            provider: "mock".to_string(),
            model: "fixture".to_string(),
            success: true,
            compile_ok: true,
            rustc_ok: true,
            tests_ok: true,
            attempts: 1,
            input_tokens: 10,
            output_tokens: 5,
            cost_usd: None,
            elapsed_ms: 100,
            generation_ms: 10,
            error: None,
        }
    }

    #[test]
    fn base64_encodes_padding_correctly() {
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn dashboard_is_self_contained_and_escapes_script_closers() {
        let html = render(&[record()], "mock", "fixture");
        assert!(html.contains("Jian"));
        assert!(html.contains("demo<\\/script>"));
        assert_eq!(html.matches("</script>").count(), 2);
        assert!(html.contains("data:image/png;base64,"));
    }

    #[test]
    fn dashboard_embeds_live_provider_metadata() {
        let html = render(&[record()], "api", "model-x");
        assert!(html.contains("\"provider\":\"api\""));
        assert!(html.contains("\"model\":\"model-x\""));
    }

    #[test]
    fn dashboard_marks_agent_sessions() {
        let html = render(&[record()], "agent", "model-x");
        assert!(html.contains("Jian"));
    }
}
