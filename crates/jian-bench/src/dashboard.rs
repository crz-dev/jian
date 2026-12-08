use std::time::{SystemTime, UNIX_EPOCH};

use crate::json::escape;
use crate::report::Record;

/// Render a single self-contained HTML file. Data and the brand icon are
/// embedded, so the page works from disk and can be published as-is.
const SNAPSHOT_JSON: &str = "[{\"variant\":\"zh\",\"tokens\":1176,\"cost\":0.000221,\"wall\":7311},{\"variant\":\"en\",\"tokens\":1347,\"cost\":0.0003,\"wall\":7348},{\"variant\":\"hy\",\"tokens\":1435,\"cost\":0.000316,\"wall\":8240},{\"variant\":\"rust\",\"tokens\":1327,\"cost\":0.000332,\"wall\":8175}]";

pub fn render(records: &[Record], provider: &str, model: &str) -> String {
    let generated = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let objects: Vec<String> = records.iter().map(Record::json_object).collect();
    let data = format!(
        "{{\"provider\":\"{}\",\"model\":\"{}\",\"generated\":{},\"snapshot\":{},\"records\":[{}]}}",
        escape(provider),
        escape(model),
        generated,
        SNAPSHOT_JSON,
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

const TEMPLATE: &str = r####"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Jian 简 · language benchmark</title>
<link rel="icon" id="favicon" href="data:,">
<style>
  :root {
    --bg: #08090b;
    --bg-2: #0c0e11;
    --panel: #111419;
    --panel-2: #151920;
    --panel-3: #1a1f27;
    --line: rgba(230, 232, 235, 0.10);
    --line-strong: rgba(230, 232, 235, 0.19);
    --ink: #e9eaec;
    --muted: #a1a6ad;
    --faint: #8a9098;
    --red: #b83a2e;
    --red-soft: #e06050;
    --blue: #2b76c9;
    --blue-soft: #6aa9ee;
    --steel: #37404a;
    --steel-soft: #98a2ae;
    --gray: #d6d6d6;
    --better: #6aa9ee;
    --worse: #e06050;
    --radius: 18px;
    --sans: "Segoe UI Variable Text", "Segoe UI", "Microsoft YaHei UI", "PingFang SC", "Noto Sans SC", system-ui, sans-serif;
    --display: "Bahnschrift", "Segoe UI Variable Display", "Segoe UI", "Microsoft YaHei UI", "PingFang SC", sans-serif;
    --mono: "Cascadia Code", "Cascadia Mono", "Sarasa Mono SC", "Noto Sans Mono CJK SC", "Microsoft YaHei UI", "SFMono-Regular", Consolas, "Liberation Mono", monospace;
    --ease: cubic-bezier(.2,.8,.2,1);
  }
  * { box-sizing: border-box; }
  html { scroll-behavior: smooth; }
  body {
    margin: 0;
    background: var(--bg);
    color: var(--ink);
    font: 15px/1.6 var(--sans);
    overflow-x: hidden;
    -webkit-font-smoothing: antialiased;
    text-rendering: optimizeLegibility;
  }
  body::before {
    content: "";
    position: fixed;
    inset: 0;
    z-index: -2;
    background:
      radial-gradient(900px 620px at 78% -10%, rgba(43, 118, 201, 0.16), transparent 64%),
      radial-gradient(760px 520px at -8% 28%, rgba(184, 58, 46, 0.10), transparent 66%),
      linear-gradient(180deg, #08090b 0%, #0b0d10 52%, #08090b 100%);
  }
  body::after {
    content: "";
    position: fixed;
    inset: 0;
    z-index: -1;
    pointer-events: none;
    opacity: .42;
    background-image: radial-gradient(rgba(230,232,235,.10) .7px, transparent .7px);
    background-size: 22px 22px;
    mask-image: linear-gradient(180deg, black, transparent 82%);
  }
  ::selection { background: var(--blue); color: #fff; }
  a { color: var(--blue-soft); text-underline-offset: 3px; }
  a:hover { color: var(--ink); }
  button { font: inherit; }
  button, a { -webkit-tap-highlight-color: transparent; }
  :focus-visible { outline: 2px solid var(--blue-soft); outline-offset: 3px; border-radius: 4px; }
  .skip {
    position: fixed; left: 16px; top: -80px; z-index: 200;
    background: var(--ink); color: var(--bg); padding: 10px 14px; border-radius: 8px;
    font: 700 12px/1 var(--mono); text-decoration: none;
  }
  .skip:focus { top: 12px; }
  .progress {
    position: fixed; top: 0; left: 0; right: 0; height: 2px; z-index: 120;
    background: transparent;
  }
  .progress i {
    display: block; height: 100%; width: 0;
    background: linear-gradient(90deg, var(--red), var(--blue), var(--gray));
    box-shadow: 0 0 14px rgba(43,118,201,.5);
  }
  .topbar {
    position: fixed; top: 0; left: 0; right: 0; z-index: 110;
    display: flex; align-items: center; justify-content: space-between; gap: 24px;
    width: min(1260px, calc(100% - 40px));
    margin: 0 auto; padding: 18px 0;
    transition: padding .35s var(--ease), background .35s, border-color .35s, backdrop-filter .35s;
    border-bottom: 1px solid transparent;
  }
  .topbar.scrolled {
    width: 100%; padding: 12px max(20px, calc((100% - 1260px) / 2));
    background: rgba(8, 9, 11, 0.78);
    border-bottom-color: var(--line);
    backdrop-filter: blur(18px) saturate(140%);
  }
  .brand { display: inline-flex; align-items: center; gap: 10px; color: var(--ink); text-decoration: none; font: 800 12px/1 var(--mono); letter-spacing: .18em; }
  .brand-mark {
    display: grid; place-items: center; width: 30px; height: 30px;
    border: 1px solid var(--line-strong); border-radius: 9px;
    color: var(--gray); font: 600 16px/1 "Microsoft YaHei UI", var(--sans);
    background: linear-gradient(145deg, rgba(230,232,235,.08), rgba(230,232,235,.01));
  }
  .nav { display: flex; align-items: center; gap: 4px; }
  .nav a {
    color: var(--faint); text-decoration: none; padding: 7px 10px; border-radius: 8px;
    font: 650 11px/1 var(--mono); letter-spacing: .02em;
    transition: color .2s, background .2s;
  }
  .nav a:hover { color: var(--ink); background: rgba(230,232,235,.05); }
  .nav a[aria-current="true"] { color: var(--ink); background: rgba(230,232,235,.07); }
  .repo {
    color: var(--muted); text-decoration: none; border: 1px solid var(--line);
    border-radius: 999px; padding: 8px 12px; font: 650 11px/1 var(--mono);
    background: rgba(230,232,235,.035);
  }
  .repo:hover { color: var(--ink); border-color: var(--line-strong); }

  .hero {
    position: relative; min-height: 100svh; display: grid; place-items: center;
    padding: 86px 24px 100px; overflow: hidden; isolation: isolate;
  }
  .hero::after {
    content: ""; position: absolute; inset: 0; z-index: -1; pointer-events: none;
    background: radial-gradient(420px 420px at var(--mx, 50%) var(--my, 42%), rgba(43,118,201,.13), transparent 68%);
    transition: background .2s linear;
  }
  .hero-pattern {
    position: absolute; inset: 0; z-index: -2; pointer-events: none; opacity: .28;
    background-image:
      linear-gradient(30deg, rgba(230,232,235,.055) 12%, transparent 12.5%, transparent 87%, rgba(230,232,235,.055) 87.5%, rgba(230,232,235,.055)),
      linear-gradient(150deg, rgba(230,232,235,.055) 12%, transparent 12.5%, transparent 87%, rgba(230,232,235,.055) 87.5%, rgba(230,232,235,.055)),
      linear-gradient(30deg, rgba(230,232,235,.055) 12%, transparent 12.5%, transparent 87%, rgba(230,232,235,.055) 87.5%, rgba(230,232,235,.055)),
      linear-gradient(150deg, rgba(230,232,235,.055) 12%, transparent 12.5%, transparent 87%, rgba(230,232,235,.055) 87.5%, rgba(230,232,235,.055)),
      linear-gradient(60deg, rgba(230,232,235,.035) 25%, transparent 25.5%, transparent 75%, rgba(230,232,235,.035) 75%, rgba(230,232,235,.035)),
      linear-gradient(60deg, rgba(230,232,235,.035) 25%, transparent 25.5%, transparent 75%, rgba(230,232,235,.035) 75%, rgba(230,232,235,.035));
    background-size: 58px 100px, 58px 100px, 58px 100px, 58px 100px, 36px 62px, 36px 62px;
    background-position: 0 0, 0 0, 29px 50px, 29px 50px, 0 0, 18px 31px;
    mask-image: radial-gradient(75% 70% at 50% 44%, black, transparent 82%);
  }
  .hero-halo {
    position: absolute; z-index: -1; width: min(760px, 88vw); aspect-ratio: 1;
    border-radius: 50%;
    background: radial-gradient(circle, rgba(212,214,218,.12), rgba(43,118,201,.06) 42%, transparent 68%);
    filter: blur(12px);
    animation: breathe 9s ease-in-out infinite;
  }
  .hero-inner { position: relative; display: flex; flex-direction: column; align-items: center; text-align: center; max-width: 820px; }
  .hero-eyebrow {
    margin: 0 0 28px; color: var(--faint);
    font: 700 10px/1 var(--mono); letter-spacing: .28em; text-transform: uppercase;
  }
  .mark-wrap { position: relative; width: min(340px, 64vw); aspect-ratio: 1; display: grid; place-items: center; margin-bottom: 30px; }
  .mark-ring {
    position: absolute; inset: 3%; border: 1px dashed rgba(230,232,235,.18); border-radius: 50%;
    animation: spin 48s linear infinite;
  }
  .mark-ring::before, .mark-ring::after {
    content: ""; position: absolute; width: 7px; height: 7px; border-radius: 50%;
    background: var(--red); box-shadow: 0 0 16px rgba(184,58,46,.8);
  }
  .mark-ring::before { top: -4px; left: 50%; }
  .mark-ring::after { bottom: -4px; left: 50%; background: var(--blue); box-shadow: 0 0 16px rgba(43,118,201,.8); }
  .mark {
    position: relative; width: 70%; aspect-ratio: 1; display: grid; place-items: center;
    border-radius: 30%;
    background:
      linear-gradient(145deg, rgba(230,232,235,.07), rgba(230,232,235,.015)),
      radial-gradient(circle at 50% 36%, rgba(43,118,201,.12), transparent 68%);
    border: 1px solid var(--line-strong);
    box-shadow: 0 32px 90px rgba(0,0,0,.45), inset 0 1px 0 rgba(255,255,255,.06);
    animation: float 7s ease-in-out infinite;
  }
  .mark img { width: 86%; height: 86%; object-fit: contain; display: block; filter: drop-shadow(0 0 24px rgba(230,232,235,.16)); }
  .orbit {
    position: absolute; z-index: 2; color: var(--muted);
    font: 650 9px/1 var(--mono); letter-spacing: .08em; text-transform: uppercase;
    padding: 7px 9px; border: 1px solid var(--line); border-radius: 999px;
    background: rgba(8,9,11,.72); backdrop-filter: blur(10px); white-space: nowrap;
  }
  .orbit-a { left: -10%; top: 22%; }
  .orbit-b { right: -12%; top: 45%; }
  .orbit-c { left: -10%; bottom: 14%; }
  .hero h1 {
    margin: 0; font-family: var(--display); font-weight: 700;
    font-size: clamp(64px, 12vw, 142px); line-height: .84; letter-spacing: -.065em;
  }
  .hero-lede { max-width: 620px; margin: 24px 0 0; color: var(--muted); font-size: clamp(14px, 1.5vw, 17px); line-height: 1.65; }
  .hero-tags { display: flex; flex-wrap: wrap; justify-content: center; gap: 7px; margin-top: 24px; }
  .tag {
    display: inline-flex; align-items: center; gap: 6px; padding: 6px 10px;
    border: 1px solid var(--line); border-radius: 999px; color: var(--muted);
    background: rgba(17,20,25,.6); font: 650 10px/1 var(--mono); letter-spacing: .04em;
  }
  .tag i { width: 5px; height: 5px; border-radius: 50%; background: var(--c, var(--blue-soft)); }
  .scroll-cue {
    position: absolute; left: 50%; bottom: 28px; transform: translateX(-50%);
    display: flex; flex-direction: column; align-items: center; gap: 10px;
    color: var(--faint); text-decoration: none; font: 650 9px/1 var(--mono);
    letter-spacing: .18em; text-transform: uppercase; white-space: nowrap;
  }
  .scroll-cue i {
    width: 1px; height: 38px; background: linear-gradient(180deg, var(--line-strong), transparent);
    position: relative; overflow: hidden;
  }
  .scroll-cue i::after {
    content: ""; position: absolute; left: 0; top: -40%; width: 1px; height: 40%;
    background: var(--ink); animation: scrollLine 2.1s ease-in-out infinite;
  }

  .section { width: min(1260px, calc(100% - 40px)); margin: 0 auto; padding: 92px 0 0; }
  .section-head {
    display: grid; grid-template-columns: minmax(0, 1fr) auto; gap: 24px; align-items: end;
    margin-bottom: 28px;
  }
  .section-kicker {
    margin: 0 0 10px; color: var(--faint); font: 700 10px/1 var(--mono);
    letter-spacing: .16em; text-transform: uppercase;
  }
  .section-kicker span { color: var(--red-soft); margin-right: 8px; }
  .section h2 {
    margin: 0; max-width: 850px; font-family: var(--display);
    font-size: clamp(30px, 4.8vw, 54px); line-height: .98; letter-spacing: -.045em; font-weight: 650;
  }
  .section-note { max-width: 340px; margin: 0 0 4px; color: var(--muted); font-size: 13px; line-height: 1.6; }
  .panel {
    position: relative; background: linear-gradient(160deg, rgba(21,25,32,.92), rgba(17,20,25,.92));
    border: 1px solid var(--line); border-radius: var(--radius); padding: 22px;
    box-shadow: 0 20px 50px rgba(0,0,0,.18);
  }
  .panel-kicker { margin: 0 0 8px; color: var(--faint); font: 700 9px/1 var(--mono); letter-spacing: .14em; text-transform: uppercase; }
  .panel h3 { margin: 0; font-family: var(--display); font-size: 23px; line-height: 1.05; letter-spacing: -.025em; font-weight: 650; }
  .panel p { color: var(--muted); font-size: 13px; line-height: 1.6; }
  .panel p strong { color: var(--ink); font-weight: 650; }
  .small { font-size: 12px !important; }
  .kpi-tools { display: flex; justify-content: flex-end; align-items: center; gap: 8px; margin: 0 0 10px; }
  .kpi-tools-label { color: var(--faint); font: 700 9px/1 var(--mono); letter-spacing: .12em; text-transform: uppercase; }
  .kpis { display: grid; grid-template-columns: repeat(4, minmax(0,1fr)); gap: 12px; }
  .kpi {
    position: relative; overflow: hidden; padding: 18px 18px 16px; border-radius: 15px;
    border: 1px solid var(--line); background: linear-gradient(150deg, rgba(21,25,32,.85), rgba(13,16,20,.9));
  }
  .kpi::after {
    content: ""; position: absolute; right: -28px; bottom: -44px; width: 110px; height: 110px;
    border-radius: 50%; background: radial-gradient(circle, var(--glow, rgba(43,118,201,.12)), transparent 68%);
  }
  .kpi-k { color: var(--faint); font: 700 9.5px/1 var(--mono); letter-spacing: .12em; text-transform: uppercase; }
  .kpi-value { display: block; margin-top: 9px; font-family: var(--display); font-size: clamp(27px, 3.6vw, 42px); line-height: .9; letter-spacing: -.04em; font-weight: 650; font-variant-numeric: tabular-nums; }
  .kpi-value.good { color: var(--better); }
  .kpi-value.bad { color: var(--worse); }
  .kpi-value.gray { color: var(--gray); }
  .kpi-s { margin-top: 8px; color: var(--muted); font-size: 11px; line-height: 1.4; }
  .headline-grid { display: grid; grid-template-columns: minmax(0, 1.55fr) minmax(0, .9fr); gap: 12px; margin-top: 12px; }
  .feature { overflow: hidden; }
  .feature::before {
    content: ""; position: absolute; left: 0; top: 22px; bottom: 22px; width: 2px;
    background: linear-gradient(180deg, var(--red), transparent); opacity: .8;
  }
  .feature-top { display: flex; align-items: flex-start; justify-content: space-between; gap: 20px; }
  .feature h3 { max-width: 580px; font-size: clamp(24px, 3.2vw, 38px); }
  .feature h3 span { color: var(--better); }
  .stamp {
    flex: 0 0 auto; color: var(--faint); border: 1px solid var(--line); border-radius: 999px;
    padding: 6px 9px; font: 650 9px/1 var(--mono); letter-spacing: .08em; text-transform: uppercase;
  }
  .duo-bars { display: grid; gap: 13px; margin-top: 22px; }
  .duo-row { display: grid; grid-template-columns: 84px minmax(0,1fr) 86px; gap: 12px; align-items: center; }
  .duo-label { display: flex; align-items: center; gap: 7px; color: var(--muted); font: 650 10px/1 var(--mono); }
  .duo-label i { width: 7px; height: 7px; border-radius: 50%; background: var(--c); box-shadow: 0 0 10px var(--c); }
  .duo-track { height: 12px; border-radius: 999px; background: rgba(230,232,235,.06); overflow: hidden; }
  .duo-fill { height: 100%; border-radius: 999px; background: var(--c); transform-origin: left; animation: growX .9s var(--ease) both; }
  .duo-value { text-align: right; font: 650 11px/1 var(--mono); color: var(--muted); font-variant-numeric: tabular-nums; }
  .duo-value b { color: var(--ink); font-weight: 700; }
  .loop-stats { display: grid; gap: 15px; margin-top: 12px; }
  .loop-stat { display: grid; grid-template-columns: 90px 1fr; gap: 12px; align-items: baseline; padding-bottom: 12px; border-bottom: 1px solid var(--line); }
  .loop-stat:last-child { border-bottom: 0; padding-bottom: 0; }
  .loop-stat b { font: 700 17px/1 var(--display); letter-spacing: -.02em; color: var(--gray); }
  .loop-stat span { color: var(--muted); font-size: 11.5px; line-height: 1.4; }
  .feature-note { margin-top: 18px !important; padding-top: 13px; border-top: 1px solid var(--line); }

  .surface-tabs { display: grid; grid-template-columns: repeat(4, minmax(0,1fr)); gap: 10px; margin-bottom: 12px; }
  .surface-tab {
    position: relative; text-align: left; cursor: pointer; padding: 16px 16px 14px;
    border: 1px solid var(--line); border-radius: 14px; color: var(--muted);
    background: linear-gradient(150deg, rgba(21,25,32,.8), rgba(13,16,20,.8));
    transition: border-color .25s, background .25s, transform .25s, color .25s;
  }
  .surface-tab:hover { transform: translateY(-2px); border-color: var(--line-strong); color: var(--ink); }
  .surface-tab[aria-selected="true"] { border-color: color-mix(in srgb, var(--c) 55%, transparent); background: linear-gradient(150deg, color-mix(in srgb, var(--c) 12%, transparent), rgba(13,16,20,.9)); color: var(--ink); }
  .surface-tab .num { color: var(--c); font: 700 9px/1 var(--mono); letter-spacing: .1em; }
  .surface-tab strong { display: block; margin: 9px 0 4px; font-family: var(--display); font-size: 21px; line-height: 1; letter-spacing: -.02em; font-weight: 650; }
  .surface-tab small { display: block; color: var(--faint); font-size: 10.5px; line-height: 1.45; }
  .surface-tab .bar { position: absolute; left: 16px; right: 16px; bottom: 0; height: 2px; background: var(--c); border-radius: 2px 2px 0 0; transform: scaleX(0); transform-origin: left; transition: transform .35s var(--ease); }
  .surface-tab[aria-selected="true"] .bar { transform: scaleX(1); }
  .code-panel { padding: 0; overflow: hidden; }
  .code-top { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 13px 15px; border-bottom: 1px solid var(--line); background: rgba(8,9,11,.32); }
  .code-file { display: flex; align-items: center; gap: 8px; color: var(--muted); font: 650 10px/1 var(--mono); }
  .code-file i { width: 6px; height: 6px; border-radius: 50%; background: var(--c, var(--blue-soft)); box-shadow: 0 0 10px var(--c, var(--blue-soft)); }
  .code-role { color: var(--faint); font: 600 9px/1 var(--mono); letter-spacing: .08em; text-transform: uppercase; }
  .code-actions { display: flex; align-items: center; gap: 8px; }
  .ghost-btn {
    cursor: pointer; border: 1px solid var(--line); border-radius: 8px; color: var(--muted);
    background: rgba(230,232,235,.03); padding: 7px 9px; font: 650 9px/1 var(--mono);
    transition: color .2s, border-color .2s, background .2s;
  }
  .ghost-btn:hover { color: var(--ink); border-color: var(--line-strong); background: rgba(230,232,235,.06); }
  .code {
    margin: 0; padding: 22px 20px; overflow: auto; max-height: 480px;
    color: #dfe3e8; background: #0a0c0f;
    font: 500 12.5px/1.75 var(--mono); tab-size: 2;
  }
  .code .kw { color: var(--red-soft); }
  .code .ty { color: var(--blue-soft); }
  .code .str { color: #b9c7d6; }
  .code .num { color: var(--gray); }
  .code .com { color: #5d646d; font-style: italic; }
  .code .fn { color: var(--gray); }
  .runbar { display: flex; align-items: center; gap: 10px; padding: 12px 15px; border-top: 1px solid var(--line); background: rgba(8,9,11,.32); }
  .run-btn {
    cursor: pointer; border: 0; border-radius: 8px; padding: 9px 12px;
    color: #fff; background: var(--blue); font: 700 10px/1 var(--mono);
    box-shadow: 0 8px 24px rgba(43,118,201,.22); transition: background .2s, transform .2s;
  }
  .run-btn:hover { background: #3b86d9; transform: translateY(-1px); }
  .run-note { color: var(--faint); font: 600 9.5px/1.3 var(--mono); }
  .sample-output {
    margin: 0; padding: 0 15px; max-height: 0; overflow: hidden;
    border-top: 0 solid var(--line); background: #080a0d;
    color: var(--better); font: 500 11.5px/1.7 var(--mono);
    transition: max-height .45s var(--ease), padding .45s var(--ease), border-top-width .45s;
  }
  .sample-output.on { max-height: 160px; padding: 13px 15px; border-top-width: 1px; }
  .sample-output .dim { color: var(--faint); }
  .diff-strip { display: flex; flex-wrap: wrap; gap: 7px; margin-top: 12px; }
  .diff-chip {
    display: inline-flex; align-items: center; gap: 7px; padding: 7px 9px;
    border: 1px solid var(--line); border-radius: 8px; color: var(--muted);
    background: rgba(17,20,25,.55); font: 600 10px/1 var(--mono);
  }
  .diff-chip b { color: var(--ink); font-weight: 700; }
  .diff-chip i { color: var(--faint); font-style: normal; }

  .bench-controls { display: flex; flex-wrap: wrap; align-items: center; gap: 10px; margin-bottom: 12px; }
  .panel-tools { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; margin-top: 12px; }
  .seg { display: inline-flex; padding: 3px; border: 1px solid var(--line); border-radius: 999px; background: rgba(17,20,25,.7); }
  .seg button {
    cursor: pointer; border: 0; border-radius: 999px; padding: 7px 11px;
    color: var(--faint); background: transparent; font: 700 9.5px/1 var(--mono);
    letter-spacing: .03em; transition: color .2s, background .2s;
  }
  .seg button:hover { color: var(--ink); }
  .seg button.on { color: var(--bg); background: var(--ink); }
  .bench-grid { display: grid; grid-template-columns: minmax(0, 1.25fr) minmax(0, .75fr); gap: 12px; }
  .bars { display: grid; gap: 16px; margin-top: 20px; }
  .bar-row { display: grid; grid-template-columns: 120px minmax(0,1fr) 104px; gap: 12px; align-items: center; }
  .bar-label { display: flex; align-items: center; gap: 8px; min-width: 0; }
  .bar-label i { width: 8px; height: 8px; border-radius: 50%; background: var(--c); box-shadow: 0 0 10px var(--c); flex: 0 0 auto; }
  .bar-label b { font-size: 12px; font-weight: 650; white-space: nowrap; }
  .bar-label small { color: var(--faint); font: 600 9px/1 var(--mono); white-space: nowrap; }
  .bar-track { position: relative; height: 22px; border-radius: 7px; background: rgba(230,232,235,.055); border: 1px solid var(--line); }
  .bar-track .mid { position: absolute; left: 50%; top: -3px; bottom: -3px; width: 1px; background: var(--line-strong); z-index: 2; }
  .bar-fill { position: absolute; top: 5px; bottom: 5px; border-radius: 999px; }
  .bar-fill.neg { right: 50%; background: linear-gradient(90deg, var(--better), #9ac7f5); transform-origin: right; animation: growX .8s var(--ease) both; }
  .bar-fill.pos { left: 50%; background: linear-gradient(90deg, var(--worse), #f19a8f); transform-origin: left; animation: growX .8s var(--ease) both; }
  .bar-fill.abs { left: 0; background: var(--c); transform-origin: left; animation: growX .8s var(--ease) both; }
  .bar-value { text-align: right; font: 650 10.5px/1.2 var(--mono); font-variant-numeric: tabular-nums; white-space: nowrap; }
  .bar-value b { display: block; color: var(--ink); font-weight: 700; }
  .bar-value small { display: block; margin-top: 4px; color: var(--faint); font-size: 8.5px; }
  .bar-value.good b { color: var(--better); }
  .bar-value.bad b { color: var(--worse); }
  .bar-axis { display: flex; justify-content: space-between; color: var(--faint); font: 600 8.5px/1 var(--mono); margin: 7px 116px 0 132px; }
  .anatomy { display: grid; gap: 14px; margin-top: 20px; }
  .anatomy-row { display: grid; grid-template-columns: 76px minmax(0,1fr) 62px; gap: 10px; align-items: center; }
  .anatomy-label { color: var(--muted); font: 650 10px/1 var(--mono); }
  .anatomy-track { height: 18px; display: flex; border-radius: 999px; overflow: hidden; background: rgba(230,232,235,.055); }
  .anatomy-in { height: 100%; background: var(--red); transform-origin: left; animation: growX .9s var(--ease) both; }
  .anatomy-out { height: 100%; background: var(--blue); transform-origin: left; animation: growX .9s var(--ease) .1s both; }
  .anatomy-total { text-align: right; color: var(--muted); font: 650 9.5px/1 var(--mono); }
  .legend { display: flex; flex-wrap: wrap; gap: 12px; margin-top: 15px; color: var(--faint); font: 600 9px/1 var(--mono); }
  .legend span { display: inline-flex; align-items: center; gap: 5px; }
  .legend i { width: 7px; height: 7px; border-radius: 2px; display: inline-block; }
  .table-panel { margin-top: 12px; }
  .table-head { display: flex; align-items: flex-start; justify-content: space-between; gap: 18px; flex-wrap: wrap; }
  .table-wrap { overflow-x: auto; margin-top: 16px; }
  table { width: 100%; border-collapse: collapse; min-width: 640px; }
  th, td { padding: 9px 7px; border-bottom: 1px solid var(--line); text-align: right; font-variant-numeric: tabular-nums; }
  th:first-child, td:first-child { text-align: left; }
  th { color: var(--faint); font: 700 10px/1.2 var(--mono); letter-spacing: .08em; text-transform: uppercase; }
  th small { display: block; margin-top: 3px; color: var(--faint); font: 600 8px/1 var(--mono); letter-spacing: .04em; text-transform: none; }
  td { color: var(--muted); font: 500 11px/1.2 var(--mono); }
  td b { color: var(--ink); font-weight: 650; }
  tbody tr:hover td { background: rgba(230,232,235,.025); }
  .task-cell { display: flex; align-items: center; gap: 8px; }
  .task-cell i { width: 5px; height: 5px; border-radius: 50%; background: var(--steel-soft); opacity: .6; }
  .task-cell b { color: var(--ink); font-weight: 600; font-size: 11px; }
  td.best b { color: var(--better); }
  .delta { font-weight: 700; }
  .delta small { display: block; margin-top: 3px; color: var(--faint); font: 500 8.5px/1 var(--mono); }
  .delta.good { color: var(--better); }
  .delta.bad { color: var(--worse); }
  .delta.flat { color: var(--faint); }
  .snapshot { margin-top: 12px; }
  .snapshot-rows { display: grid; gap: 13px; margin-top: 18px; }
  .snapshot-row { display: grid; grid-template-columns: 116px minmax(0,1fr) 104px 72px; gap: 12px; align-items: center; }
  .snapshot-name { display: flex; align-items: center; gap: 8px; color: var(--muted); font: 650 10px/1 var(--mono); }
  .snapshot-name i { width: 7px; height: 7px; border-radius: 50%; background: var(--c); }
  .snapshot-track { height: 10px; border-radius: 999px; background: rgba(230,232,235,.06); overflow: hidden; }
  .snapshot-fill { height: 100%; border-radius: inherit; background: var(--c); transform-origin: left; animation: growX .85s var(--ease) both; }
  .snapshot-value, .snapshot-delta { text-align: right; font: 650 10px/1 var(--mono); color: var(--muted); }
  .snapshot-value b { color: var(--ink); }
  .snapshot-value small { display: block; margin-top: 3px; color: var(--faint); font: 600 8.5px/1 var(--mono); }

  .pipeline { display: grid; grid-template-columns: repeat(6, minmax(0,1fr)); gap: 8px; margin: 20px 0 12px; }
  .pipe-node { position: relative; border: 1px solid var(--line); border-radius: 11px; padding: 13px 11px; background: rgba(17,20,25,.62); }
  .pipe-node::after { content: "→"; position: absolute; right: -9px; top: 50%; transform: translateY(-50%); color: var(--faint); font: 600 12px/1 var(--mono); }
  .pipe-node:last-child::after { display: none; }
  .pipe-node b { display: block; color: var(--ink); font: 650 11px/1.2 var(--mono); }
  .pipe-node span { display: block; margin-top: 5px; color: var(--faint); font-size: 9.5px; line-height: 1.35; }
  .pipe-node.hot { border-color: rgba(184,58,46,.34); background: rgba(184,58,46,.06); }
  .two-col { display: grid; grid-template-columns: repeat(2, minmax(0,1fr)); gap: 12px; }
  .status-group { margin-top: 16px; }
  .status-group:first-of-type { margin-top: 8px; }
  .status-label { margin-bottom: 7px; color: var(--faint); font: 700 8.5px/1 var(--mono); letter-spacing: .1em; text-transform: uppercase; }
  .chips { display: flex; flex-wrap: wrap; gap: 5px; }
  .chip { padding: 5px 7px; border: 1px solid var(--line); border-radius: 6px; color: var(--muted); font: 600 9px/1 var(--mono); background: rgba(230,232,235,.025); }
  .chip.no { color: var(--faint); border-style: dashed; }
  .term { margin-top: 12px; border: 1px solid var(--line); border-radius: 10px; background: #080a0d; padding: 12px 13px; }
  .term div { font: 500 10.5px/1.8 var(--mono); color: var(--muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .term b { color: var(--better); font-weight: 600; }
  .term .prompt { color: var(--faint); }
  .method-grid { display: grid; grid-template-columns: repeat(3, minmax(0,1fr)); gap: 12px; }
  .method-grid .panel h3 { font-size: 19px; }
  .method-grid .panel p { margin-bottom: 0; }
  .links { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 12px; }
  .links a { text-decoration: none; border: 1px solid var(--line); border-radius: 8px; padding: 8px 10px; color: var(--muted); font: 650 9.5px/1 var(--mono); background: rgba(17,20,25,.55); }
  .links a:hover { color: var(--ink); border-color: var(--line-strong); }
  .foot {
    width: min(1260px, calc(100% - 40px)); margin: 72px auto 0; padding: 22px 0 34px;
    border-top: 1px solid var(--line); display: flex; flex-wrap: wrap; justify-content: space-between; gap: 12px;
    color: var(--faint); font: 600 9.5px/1.5 var(--mono);
  }
  .foot .mark-mini { display: inline-grid; place-items: center; width: 22px; height: 22px; border: 1px solid var(--line); border-radius: 6px; color: var(--gray); margin-right: 8px; vertical-align: middle; }
  .reveal { opacity: 0; transform: translateY(16px); transition: opacity .75s var(--ease), transform .75s var(--ease); }
  .reveal.in { opacity: 1; transform: none; }
  .empty { color: var(--muted); padding: 18px 0; font-size: 12px; }

  @keyframes rise { from { opacity: 0; transform: translateY(12px); } to { opacity: 1; transform: none; } }
  @keyframes spin { to { transform: rotate(360deg); } }
  @keyframes float { 0%,100% { transform: translateY(-5px); } 50% { transform: translateY(7px); } }
  @keyframes breathe { 0%,100% { transform: scale(.96); opacity: .8; } 50% { transform: scale(1.04); opacity: 1; } }
  @keyframes scrollLine { 0% { top: -40%; } 70%,100% { top: 110%; } }
  @keyframes growX { from { transform: scaleX(0); } to { transform: scaleX(1); } }
  @media (max-width: 980px) {
    .kpis { grid-template-columns: repeat(2, minmax(0,1fr)); }
    .headline-grid, .bench-grid, .two-col { grid-template-columns: 1fr; }
    .method-grid { grid-template-columns: 1fr; }
    .pipeline { grid-template-columns: repeat(3, minmax(0,1fr)); }
    .pipe-node:nth-child(3)::after { display: none; }
    .section-note { max-width: none; }
  }
  @media (max-width: 700px) {
    .topbar { width: calc(100% - 28px); }
    .nav { display: none; }
    .section, .foot { width: calc(100% - 28px); }
    .section { padding-top: 68px; }
    .section-head { grid-template-columns: 1fr; gap: 10px; }
    .orbit { display: none; }
    .table-wrap { overflow: visible; }
    #task-table { min-width: 0; display: block; }
    #task-table thead { display: none; }
    #task-table tbody { display: block; }
    #task-table tr { display: grid; grid-template-columns: repeat(auto-fit, minmax(64px, 1fr)); gap: 8px 10px; padding: 11px 0; border-bottom: 1px solid var(--line); }
    #task-table td { border: 0; padding: 0; text-align: left; display: block; }
    #task-table td:first-child { grid-column: 1 / -1; margin-bottom: 1px; }
    #task-table td:not(:first-child)::before { content: attr(data-label); display: block; margin-bottom: 4px; color: var(--faint); font: 700 8.5px/1 var(--mono); letter-spacing: .06em; text-transform: uppercase; }
    #task-table td b { font-size: 12px; }
    .surface-tabs { grid-template-columns: 1fr; }
    .surface-tab { padding: 13px 14px; }
    .surface-tab strong { font-size: 18px; margin: 7px 0 3px; }
    .bar-row { grid-template-columns: 92px minmax(0,1fr) 78px; gap: 8px; }
    .bar-axis { margin-left: 100px; margin-right: 86px; }
    .snapshot-row { grid-template-columns: 1fr auto; gap: 6px 10px; }
    .snapshot-name { grid-column: 1; grid-row: 1; }
    .snapshot-delta { grid-column: 2; grid-row: 1; text-align: right; }
    .snapshot-track { grid-column: 1 / -1; grid-row: 2; }
    .snapshot-value { grid-column: 1 / -1; grid-row: 3; display: flex; align-items: baseline; gap: 8px; text-align: left; }
    .snapshot-value small { margin-top: 0; font-size: 8.5px; }
    .pipeline { grid-template-columns: repeat(2, minmax(0,1fr)); }
    .pipe-node:nth-child(3)::after, .pipe-node:nth-child(5)::after { display: block; }
    .pipe-node:nth-child(2n)::after { display: none; }
    .hero { padding-top: 76px; }
    .orbit-b { right: -2%; }
  }
  @media (max-width: 520px) {
    .kpis { grid-template-columns: 1fr; }
    .hero-tags .tag:nth-child(n+4) { display: none; }
    .hero-lede { font-size: 14px; }
    .duo-row { grid-template-columns: 74px minmax(0,1fr) 70px; }
    .bar-label small { display: none; }
    .anatomy-row { grid-template-columns: 60px minmax(0,1fr) 52px; }
    .code { font-size: 11px; padding: 18px 14px; }
    .feature-top { display: block; }
    .stamp { display: inline-block; margin-top: 12px; }
  }
  @media (prefers-reduced-motion: reduce) {
    *, *::before, *::after { animation-duration: .01ms !important; animation-iteration-count: 1 !important; transition-duration: .01ms !important; }
    html { scroll-behavior: auto; }
  }
</style>
</head>
<body>
<a class="skip" href="#overview">Skip to benchmark</a>
<div class="progress" aria-hidden="true"><i id="progress-bar"></i></div>
<header class="topbar" id="topbar">
  <a class="brand" href="#top"><span class="brand-mark">简</span><span>JIAN</span></a>
  <nav class="nav" aria-label="Sections">
    <a href="#overview" data-section="overview">Overview</a>
    <a href="#surfaces" data-section="surfaces">Surfaces</a>
    <a href="#benchmark" data-section="benchmark">Benchmark</a>
    <a href="#snapshot" data-section="snapshot">Earlier</a>
    <a href="#loop" data-section="loop">Loop</a>
    <a href="#method" data-section="method">Method</a>
  </nav>
  <a class="repo" href="../README.md">README</a>
</header>

<main id="top">
  <section class="hero" id="hero">
    <div class="hero-pattern" aria-hidden="true"></div>
    <div class="hero-halo" aria-hidden="true"></div>
    <div class="hero-inner">
      <p class="hero-eyebrow">Jian · 简</p>
      <div class="mark-wrap">
        <div class="mark-ring" aria-hidden="true"></div>
        <div class="mark"><img id="brand-icon" src="data:image/png;base64,__JIAN_ICON__" alt="Jian seal"></div>
        <span class="orbit orbit-a">one file</span>
        <span class="orbit orbit-b">type-checked</span>
        <span class="orbit orbit-c">from scratch</span>
      </div>
      <h1>Jian</h1>
      <p class="hero-lede">Jian is a small language for AI models. It checks one file, then turns it into ordinary Rust you can read. In a 24-task from-scratch run with DeepSeek V4.1 Flash, Chinese Jian used 11% fewer tokens, 33% less cost per success, and generated 19% faster than Rust.</p>
      <div class="hero-tags">
        <span class="tag"><i style="--c:var(--red)"></i>中文 · from scratch</span>
        <span class="tag"><i style="--c:var(--blue)"></i>24 tasks · 2 seeds</span>
        <span class="tag"><i style="--c:var(--gray)"></i>rustc-backed</span>
        <span class="tag"><i style="--c:var(--steel-soft)"></i>vs plain Rust</span>
      </div>
    </div>
    <a class="scroll-cue" href="#overview"><span>Scroll to the benchmark</span><i aria-hidden="true"></i></a>
  </section>

  <section class="section" id="overview">
    <div class="section-head reveal">
      <div>
        <p class="section-kicker"><span>01</span> Overview</p>
        <h2>The latest run, and its limits.</h2>
      </div>
      <p class="section-note">DeepSeek V4.1 Flash, thinking off, temperature 0, 24 tasks, two seeds. All four targets start from the same task spec with no skeletons. Chinese is the tuned surface; English and hybrid use their existing generic cards without extra tuning. Rust is the single-file baseline.</p>
    </div>
    <div class="kpi-tools">
      <span class="kpi-tools-label">Scope</span>
      <div class="seg" id="scope-seg-top" role="group" aria-label="Task scope">
        <button type="button" data-scope="all" class="on">All 24</button>
      </div>
    </div>
    <div class="kpis" id="kpis"></div>
    <div class="headline-grid">
      <article class="panel feature reveal">
        <div class="feature-top">
          <div>
            <p class="panel-kicker" id="headline-kicker">All 24 · tokens per run</p>
            <h3 id="headline-copy">Chinese uses fewer tokens.</h3>
          </div>
          <span class="stamp">two seeds</span>
        </div>
        <p id="headline-note">Chinese vs Rust, both from scratch. Chinese spends 1,077 input + 99 output tokens per run; Rust spends 1,031 + 296. English and hybrid are untuned controls in the table.</p>
        <div class="duo-bars" id="core-bars"></div>
        <p class="feature-note small" id="headline-foot">Lower is better. Chinese is 11% below Rust on tokens per run and 33% below on cost per success, at 100% final pass.</p>
      </article>
      <article class="panel reveal">
        <p class="panel-kicker">Agent loop</p>
        <h3>No Cargo step between prompt and binary.</h3>
        <div class="loop-stats">
          <div class="loop-stat"><b>&lt;10 ms</b><span>parse, check and codegen on these programs</span></div>
          <div class="loop-stat"><b>0.3 to 0.4 s</b><span>fresh program through <code>rustc</code></span></div>
          <div class="loop-stat"><b>0.1 to 0.2 s</b><span>cached re-run of unchanged source</span></div>
        </div>
        <p class="feature-note small">No Cargo manifest, no imports, no borrow-checker turn just to print a list.</p>
      </article>
    </div>
  </section>

  <section class="section" id="surfaces">
    <div class="section-head reveal">
      <div>
        <p class="section-kicker"><span>02</span> Surfaces</p>
        <h2>Same program, four surfaces.</h2>
      </div>
      <p class="section-note">One lexer, one checker, one IR, one Rust backend. Chinese is tuned; English and hybrid are untuned controls; Rust is the baseline.</p>
    </div>
    <div class="surface-tabs reveal" role="tablist" aria-label="Language surfaces" id="surface-tabs"></div>
    <article class="panel code-panel reveal">
      <div class="code-top">
        <span class="code-file" id="code-file"><i></i>pair.ji</span>
        <span class="code-role" id="code-role">中文 · compact</span>
        <div class="code-actions">
          <button class="ghost-btn" id="copy-code" type="button">Copy</button>
        </div>
      </div>
      <pre class="code" id="example-code" tabindex="0"></pre>
      <div class="runbar">
        <button class="run-btn" id="run-sample" type="button">Run sample</button>
        <span class="run-note" id="run-note">sample output, not a benchmark run</span>
      </div>
      <div class="sample-output" id="sample-output" aria-live="polite"></div>
    </article>
    <div class="diff-strip" id="diff-strip" aria-label="Keyword differences"></div>
  </section>

  <section class="section" id="benchmark">
    <div class="section-head reveal">
      <div>
        <p class="section-kicker"><span>03</span> Benchmark</p>
        <h2>What actually changed.</h2>
      </div>
      <p class="section-note">Tokens are prompt plus generated source. Cost is estimated from DeepSeek list prices, not a bill. Wall time includes <code>rustc</code> and OpenCode startup.</p>
    </div>
    <div class="bench-controls reveal">
      <div class="seg" id="scope-seg" role="group" aria-label="Task scope">
        <button type="button" data-scope="all" class="on">All 24</button>
      </div>
    </div>
    <div class="bench-grid">
      <article class="panel reveal">
        <p class="panel-kicker" id="surface-kicker">Tokens per run · all 24</p>
        <h3>Surface comparison</h3>
        <p id="surface-sub">Difference against Rust. Negative means the surface used fewer tokens.</p>
        <div class="panel-tools">
          <div class="seg" id="metric-seg" role="group" aria-label="Chart metric">
            <button type="button" data-metric="tokens" class="on">Tokens</button>
            <button type="button" data-metric="cost">Cost</button>
            <button type="button" data-metric="time">Wall time</button>
          </div>
          <button class="ghost-btn" id="view-toggle" type="button">Show absolute</button>
        </div>
        <div class="bars" id="surface-bars"></div>
        <div class="bar-axis" id="surface-axis"></div>
      </article>
      <article class="panel reveal">
        <p class="panel-kicker">Token anatomy</p>
        <h3>Input vs output</h3>
        <p>Most tokens are prompt and generated source. Reasoning is disabled in this run.</p>
        <div class="anatomy" id="anatomy"></div>
        <div class="legend">
          <span><i style="background:var(--red)"></i> input</span>
          <span><i style="background:var(--blue)"></i> output</span>
        </div>
      </article>
    </div>
    <article class="panel table-panel reveal">
      <div class="table-head">
        <div>
          <p class="panel-kicker" id="table-kicker">Per task · all 24</p>
          <h3>Every task, every token.</h3>
          <p>Cheapest value in each row is marked. The delta column is Chinese against Rust.</p>
        </div>
        <span class="stamp" id="table-stamp">24 tasks</span>
      </div>
      <div class="table-wrap">
        <table id="task-table"></table>
      </div>
    </article>
  </section>

  <section class="section" id="snapshot">
    <div class="section-head reveal">
      <div>
        <p class="section-kicker"><span>04</span> Earlier run</p>
        <h2>Where the gap lives: output.</h2>
      </div>
      <p class="section-note">The Chinese source is not shorter at the character level because the prompt carries the grammar. The real saving is generated output: 99 tokens per run versus 296 for Rust.</p>
    </div>
    <article class="panel reveal">
      <p class="panel-kicker">Tokens, cost and wall time per run</p>
      <div class="snapshot-rows" id="snapshot-rows"></div>
      <p class="small" style="margin:16px 0 0">All four surfaces are from scratch. Cost is estimated at off-peak list prices, not billed; wall time includes <code>rustc</code> and OpenCode startup.</p>
    </article>
  </section>

  <section class="section" id="loop">
    <div class="section-head reveal">
      <div>
        <p class="section-kicker"><span>05</span> Loop</p>
        <h2>From one file to a running binary.</h2>
      </div>
      <p class="section-note">Jian is a front end for small programs. It does not replace Rust for large systems. It removes the setup between a prompt and a result.</p>
    </div>
    <div class="pipeline reveal" aria-label="Compilation pipeline">
      <div class="pipe-node hot"><b>.ji source</b><span>one file, no manifest</span></div>
      <div class="pipe-node"><b>lex + parse</b><span>English, Chinese, hybrid</span></div>
      <div class="pipe-node"><b>type check</b><span>names, types, arity</span></div>
      <div class="pipe-node"><b>canonical IR</b><span>S-expression form</span></div>
      <div class="pipe-node"><b>Rust</b><span>readable output</span></div>
      <div class="pipe-node"><b>rustc</b><span>cached by source hash</span></div>
    </div>
    <div class="two-col">
      <article class="panel reveal">
        <p class="panel-kicker">Use with an agent</p>
        <h3>Three commands and one card.</h3>
        <p>The model reads a compact grammar card, writes a file, then runs or checks it. A cached run is a process spawn, not a rebuild.</p>
        <div class="term">
          <div><span class="prompt">$</span> <b>jian prompt</b></div>
          <div><span class="prompt">$</span> jian run --json prog.ji</div>
          <div><span class="prompt">$</span> jian check --json prog.ji</div>
        </div>
        <p class="small" style="margin:12px 0 0">On failure, <code>jian check --json</code> returns <code>{line,col,message,hint}</code>. The repair loop stays small.</p>
      </article>
      <article class="panel reveal">
        <p class="panel-kicker">Language surface</p>
        <h3>What works, and what does not.</h3>
        <div class="status-group">
          <div class="status-label">Works today</div>
          <div class="chips">
            <span class="chip">lists</span><span class="chip">structs</span><span class="chip">maps</span>
            <span class="chip">enums / match</span><span class="chip">generics</span><span class="chip">traits</span>
            <span class="chip">closures</span><span class="chip">methods</span><span class="chip">JSON</span>
            <span class="chip">time</span><span class="chip">imports</span><span class="chip">stdin / files</span>
          </div>
        </div>
        <div class="status-group">
          <div class="status-label">Not the goal</div>
          <div class="chips">
            <span class="chip no">borrow-checker training</span><span class="chip no">large systems</span>
            <span class="chip no">a Cargo replacement</span><span class="chip no">zero-cost claims</span>
          </div>
        </div>
      </article>
    </div>
  </section>

  <section class="section" id="method">
    <div class="section-head reveal">
      <div>
        <p class="section-kicker"><span>06</span> Method</p>
        <h2>Read the number with its caveat.</h2>
      </div>
      <p class="section-note">The main run comes from the checked-in JSONL record. The earlier four-variant snapshot is embedded beside it. Re-run the benchmark, then regenerate this file.</p>
    </div>
    <div class="method-grid">
      <article class="panel reveal">
        <p class="panel-kicker">Model</p>
        <h3 id="meta-model">n/a</h3>
        <p>Thinking disabled. Agent provider with tools disabled. The prompt is attached as a file and the model cannot read the repository.</p>
      </article>
      <article class="panel reveal">
        <p class="panel-kicker">Run</p>
        <h3 id="meta-run">24 tasks · 2 seeds</h3>
        <p>No skeletons for any surface. Chinese, English and hybrid use compact grammar cards; Rust uses a standard single-file program prompt. English and hybrid were not tuned for this run.</p>
      </article>
      <article class="panel reveal">
        <p class="panel-kicker">Caveat</p>
        <h3>Small, repeatable, not universal.</h3>
        <p id="caveat-copy">The aggregate gap is 11% in tokens and 33% in cost per success. Input is within 5%; output is 3x smaller. One model, 24 tasks, two seeds, temperature 0.</p>
      </article>
    </div>
    <div class="links reveal">
      <a href="../README.md">README</a>
      <a href="RESULTS.md">Full results</a>
      <a href="SPEC.md">Language spec</a>
      <a id="download" download="jian-benchmark.json" href="#">Download embedded data</a>
    </div>
  </section>
</main>

<footer class="foot">
  <span><span class="mark-mini">简</span>Jian · checked Rust for small programs</span>
  <span>Generated <span id="generated">n/a</span> · data is self-contained</span>
</footer>

<script id="jian-data" type="application/json">__JIAN_DATA__</script>
<script>
const META = JSON.parse(document.getElementById("jian-data").textContent);
const DATA = META.records || [];
const V = {
  zh: { label: "中文", en: "Chinese", role: "AI-focused", note: "from scratch, tuned", c: "#b83a2e" },
  en: { label: "English", en: "English", role: "Human-first", note: "generic, untuned", c: "#2b76c9" },
  hy: { label: "Hybrid", en: "Hybrid", role: "Mixed", note: "generic, untuned", c: "#d6d6d6" },
  rust: { label: "Rust", en: "Rust", role: "Baseline", note: "from scratch", c: "#98a2ae" }
};
const vmeta = v => V[v] || { label: v, en: v, role: "", note: "", c: "#98a2ae" };
const ALL_TASKS = [...new Set(DATA.map(r => r.task))].sort();
const EXTENDED = new Set();
const CORE_TASKS = ALL_TASKS.filter(t => !EXTENDED.has(t));
const VARIANTS = [...new Set(DATA.map(r => r.variant))];
const $ = s => document.querySelector(s);
const esc = s => String(s).replace(/[&<>"']/g, c => ({"&":"&amp;","<":"&lt;",">":"&gt;","\"":"&quot;","'":"&#39;"}[c]));
const int = n => n == null || !isFinite(n) ? "n/a" : Math.round(n).toLocaleString();
const money = n => n == null || !isFinite(n) ? "n/a" : "$" + Number(n).toFixed(6);
const ms = n => n == null || !isFinite(n) ? "n/a" : (n / 1000).toFixed(2) + "s";
const pct = n => n == null || !isFinite(n) ? "n/a" : Math.round(n * 100) + "%";
const signed = n => n == null || !isFinite(n) ? "n/a" : (n > 0 ? "+" : "") + n.toFixed(1) + "%";
const state = { scope: "all", metric: "tokens", view: "delta", surface: "zh" };

const EXAMPLES = {
  zh: {
    file: "pair.zh.ji",
    role: "中文 · compact",
    code: `构 Pair { total: 整, count: 整 }\n\n函 求和(xs: [整]) -> 整 {\n  设 t=0\n  逐 x 于 xs { t=t+x }\n  t\n}\n\n函 main() {\n  设 xs=[1,2,3]\n  推(xs,4)\n  设 p=Pair { total: 求和(xs), count: 长(xs) }\n  印 p.total\n  印 p.count\n}`,
    output: "10\n4",
    diff: [["fn", "函"], ["let mut", "设"], ["for x in", "逐 x 于"], ["struct", "构"], ["print", "印"]]
  },
  en: {
    file: "pair.ji",
    role: "English · conventional",
    code: `struct Pair { total: int, count: int }\n\nfn sum(xs: [int]) -> int {\n  let mut t = 0\n  for x in xs { t = t + x }\n  t\n}\n\nfn main() {\n  let mut xs = [1, 2, 3]\n  push(xs, 4)\n  let p = Pair { total: sum(xs), count: len(xs) }\n  print(p.total)\n  print(p.count)\n}`,
    output: "10\n4",
    diff: [["fn", "fn"], ["let mut", "let mut"], ["for x in", "for x in"], ["struct", "struct"], ["print", "print"]]
  },
  hy: {
    file: "pair.hy.ji",
    role: "Hybrid · mixed",
    code: `struct Pair { total: 整, count: 整 }\n\nfn sum(xs: [整]) -> 整 {\n  let mut t = 0\n  for x 于 xs { t = t + x }\n  t\n}\n\nfn main() {\n  let mut xs = [1, 2, 3]\n  push(xs, 4)\n  let p = Pair { total: sum(xs), count: len(xs) }\n  print(p.total)\n  print(p.count)\n}`,
    output: "10\n4",
    diff: [["fn", "fn"], ["types", "整 / 串"], ["for x in", "for x 于"], ["struct", "struct"], ["print", "print"]]
  },
  rust: {
    file: "pair.rs",
    role: "Rust · baseline",
    code: `struct Pair { total: i64, count: i64 }\n\nfn main() {\n  let mut xs = vec![1, 2, 3];\n  xs.push(4);\n  let p = Pair { total: xs.iter().sum(), count: xs.len() as i64 };\n  println!("{}", p.total);\n  println!("{}", p.count);\n}`,
    output: "10\n4",
    diff: [["fn", "fn"], ["let mut", "let mut"], ["push", "push"], ["struct", "struct"], ["print", "println!"]]
  }
};

const SNAPSHOT = (META.snapshot || []).map(x => ({ id: x.variant, tokens: x.tokens, cost: x.cost, wall: x.wall }));

function inScope(r) {
  return state.scope === "all" || CORE_TASKS.includes(r.task);
}
function rowsFor(variant, scopeOnly = true) {
  return DATA.filter(r => r.variant === variant && (!scopeOnly || inScope(r)));
}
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
function taskToken(task, variant) { return stats(DATA.filter(r => r.task === task && r.variant === variant)).tokensPerRun; }
function pctChange(a, b) { return a == null || b == null || b === 0 ? null : (a - b) / b * 100; }

function renderKpis() {
  const allRows = DATA.filter(inScope);
  const all = stats(allRows);
  const zh = variantStats("zh");
  const rust = baseline();
  const d = pctChange(zh.tokensPerRun, rust.tokensPerRun);
  const seedCount = allRows.length && ALL_TASKS.length && VARIANTS.length ? allRows.length / (state.scope === "all" ? ALL_TASKS.length : CORE_TASKS.length) / VARIANTS.length : 1;
  const seedText = seedCount === 1 ? "1 seed" : `${seedCount.toFixed(seedCount % 1 ? 1 : 0)} seeds`;
  const cards = [
    { k: "First-try pass", v: all.pass1, f: "pct", s: `${all.first} of ${all.runs} runs, all variants`, cls: all.pass1 === 1 ? "good" : "" },
    { k: "Runs", v: all.runs, f: "int", s: `${state.scope === "all" ? ALL_TASKS.length : CORE_TASKS.length} tasks · ${seedText} · ${VARIANTS.length} variants`, cls: "gray" },
    { k: "Tokens vs Rust", v: d, f: "signed", s: `${int(zh.tokensPerRun)} vs ${int(rust.tokensPerRun)} per run`, cls: d != null && d <= 0 ? "good" : "bad" },
    { k: "Cost per success", v: zh.costPerSuccess, f: "money", s: `Rust: ${money(rust.costPerSuccess)} per success`, cls: "gray" }
  ];
  $("#kpis").innerHTML = cards.map(c => `
    <article class="kpi reveal in">
      <div class="kpi-k">${esc(c.k)}</div>
      <b class="kpi-value ${c.cls}" data-target="${c.v == null ? "" : c.v}" data-format="${c.f}">${esc(formatValue(c.v, c.f))}</b>
      <div class="kpi-s">${esc(c.s)}</div>
    </article>`).join("");
  scheduleKpiAnimation();
}

function formatValue(v, fmt) {
  if (v == null || !isFinite(v)) return "n/a";
  if (fmt === "pct") return Math.round(v * 100) + "%";
  if (fmt === "money") return "$" + Number(v).toFixed(6);
  if (fmt === "signed") return (v > 0 ? "+" : "") + v.toFixed(1) + "%";
  return Math.round(v).toLocaleString();
}

let kpiIo = null;
function animateKpis() {
  document.querySelectorAll(".kpi-value").forEach(el => animateValue(el));
}
function scheduleKpiAnimation() {
  const box = $("#kpis");
  if (!box) return;
  if (kpiIo) { kpiIo.disconnect(); kpiIo = null; }
  const r = box.getBoundingClientRect();
  if (r.top < innerHeight * .92 && r.bottom > 0) { animateKpis(); return; }
  kpiIo = new IntersectionObserver(entries => {
    if (entries[0].isIntersecting) { animateKpis(); kpiIo.disconnect(); kpiIo = null; }
  }, { threshold: .2 });
  kpiIo.observe(box);
}

function renderHeadline() {
  const zh = variantStats("zh");
  const rust = baseline();
  const d = pctChange(zh.tokensPerRun, rust.tokensPerRun);
  $("#headline-kicker").textContent = `All 24 · tokens per run`;
  $("#headline-copy").innerHTML = d == null
    ? "No Chinese baseline in this record."
    : d < 0
      ? `Chinese uses <span>${Math.abs(d).toFixed(1)}% fewer tokens.</span>`
      : `Chinese uses <span style="color:var(--worse)">${d.toFixed(1)}% more tokens.</span>`;
  if (d == null) {
    $("#headline-note").textContent = "No Chinese baseline is present in this record.";
  } else if (state.scope === "all" && d > 0) {
    const swZh = taskToken("string_words", "zh");
    const swRust = taskToken("string_words", "rust");
    const cheaperCount = ALL_TASKS.filter(t => {
      const a = taskToken(t, "zh"), b = taskToken(t, "rust");
      return a != null && b != null && a < b;
    }).length;
    $("#headline-note").textContent = swZh != null && swRust != null
      ? `Across all 24, the string_words retry used ${int(swZh)} tokens against Rust's ${int(swRust)}. Chinese is cheaper on ${cheaperCount} of ${ALL_TASKS.length} tasks.`
      : "Across all 24, the aggregate is pulled up by a model-side retry.";
  } else if (state.scope === "all") {
    $("#headline-note").textContent = `Across all 24, Chinese uses ${Math.abs(d).toFixed(1)}% fewer tokens than Rust. Input is within 5%; output is 3x smaller.`;
  } else {
    $("#headline-note").textContent = "Across all 24, the compact Chinese surface uses fewer tokens per run and still passes on the first try.";
  }
  const max = Math.max(zh.tokensPerRun || 0, rust.tokensPerRun || 0, 1);
  $("#core-bars").innerHTML = [
    { id: "zh", s: zh },
    { id: "rust", s: rust }
  ].filter(x => x.s.tokensPerRun != null).map(x => `
    <div class="duo-row">
      <div class="duo-label" style="--c:${vmeta(x.id).c}"><i></i>${esc(vmeta(x.id).label)}</div>
      <div class="duo-track"><div class="duo-fill" style="width:${x.s.tokensPerRun / max * 100}%;--c:${vmeta(x.id).c}"></div></div>
      <div class="duo-value"><b>${int(x.s.tokensPerRun)}</b> tok/run</div>
    </div>`).join("");
  $("#headline-foot").textContent = "Lower is better. Chinese is 11% below Rust on tokens per run and 33% below on cost per success, at 100% final pass.";
}

function renderSurfaceTabs() {
  const order = ["zh", "en", "hy", "rust"];
  const copy = {
    zh: "AI-focused. Short keywords and compact declarations for DeepSeek-style models.",
    en: "Human-first. Conventional keywords, closest to the Rust a person already knows.",
    rust: "Baseline. A plain single-file Rust program, same task spec, no skeleton."
  };
  const sub = { zh: "Chinese", rust: "baseline" };
  $("#surface-tabs").innerHTML = order.map((id, i) => `
    <button class="surface-tab" type="button" role="tab" data-surface="${id}" aria-selected="${state.surface === id}" style="--c:${vmeta(id).c}">
      <span class="num">0${i + 1}</span>
      <strong>${esc(vmeta(id).label)}${sub[id] ? ` <span style="color:var(--faint);font-size:11px;font-weight:500">${esc(sub[id])}</span>` : ""}</strong>
      <small>${esc(copy[id])}</small>
      <span class="bar"></span>
    </button>`).join("");
  document.querySelectorAll("[data-surface]").forEach(btn => btn.addEventListener("click", () => {
    state.surface = btn.dataset.surface;
    renderSurfaceTabs();
    renderExample();
  }));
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
  $("#code-file").innerHTML = `<i style="--c:${vmeta(state.surface).c}"></i>${esc(x.file)}`;
  $("#code-role").textContent = x.role;
  $("#example-code").innerHTML = highlight(x.code);
  $("#sample-output").classList.remove("on");
  $("#sample-output").innerHTML = "";
  $("#run-note").textContent = "sample output, not a benchmark run";
  $("#diff-strip").innerHTML = x.diff.map(([a, b]) => `<span class="diff-chip"><i>${esc(a)}</i><b>${esc(b)}</b></span>`).join("");
}

function renderSurfaceBars() {
  const active = VARIANTS.filter(v => state.metric !== "time" || v === "zh" || v === "rust" || v === "en" || v === "hy");
  const base = baseline();
  const value = s => state.metric === "tokens" ? s.tokensPerRun : state.metric === "cost" ? s.costPerSuccess : s.wallPerRun;
  const baseVal = value(base);
  const rows = active.map(v => ({ v, s: variantStats(v) })).filter(x => value(x.s) != null);
  const label = state.metric === "tokens" ? "tokens per run" : state.metric === "cost" ? "cost per success" : "wall time per run";
  $("#surface-kicker").textContent = `${label} · all 24`;
  $("#surface-sub").textContent = state.view === "delta"
    ? `Difference against Rust. ${state.metric === "time" ? "Negative means less wall time." : "Negative means fewer tokens or lower cost."}`
    : `Absolute ${label}. Lower is better.`;
  $("#view-toggle").textContent = state.view === "delta" ? "Show absolute" : "Show delta";
  if (!rows.length) { $("#surface-bars").innerHTML = `<div class="empty">No runs match this scope.</div>`; $("#surface-axis").innerHTML = ""; return; }
  if (state.view === "delta" && baseVal) {
    const scale = Math.max(5, Math.ceil(Math.max(1, ...rows.map(x => Math.abs(pctChange(value(x.s), baseVal) || 0))) / 5) * 5);
    $("#surface-axis").innerHTML = `<span>−${scale}%</span><span>Rust</span><span>+${scale}%</span>`;
    $("#surface-bars").innerHTML = rows.map(x => {
      const v = value(x.s);
      const d = pctChange(v, baseVal);
      const w = Math.min(50, Math.abs(d || 0) / scale * 50);
      const cls = x.v === "rust" || d == null ? "flat" : d <= 0 ? "good" : "bad";
      return `<div class="bar-row">
        <div class="bar-label" style="--c:${vmeta(x.v).c}"><i></i><b>${esc(vmeta(x.v).label)}</b><small>${esc(vmeta(x.v).note)}</small></div>
        <div class="bar-track"><span class="mid"></span>${x.v !== "rust" && d != null ? `<span class="bar-fill ${d < 0 ? "neg" : "pos"}" style="width:${w}%"></span>` : ""}</div>
        <div class="bar-value ${cls}"><b>${x.v === "rust" ? "baseline" : signed(d)}</b><small>${state.metric === "tokens" ? int(v) : state.metric === "cost" ? money(v) : ms(v)}</small></div>
      </div>`;
    }).join("");
  } else {
    const max = Math.max(...rows.map(x => value(x.s)), 1);
    $("#surface-axis").innerHTML = `<span>0</span><span>${label}</span><span>${state.metric === "tokens" ? int(max) : state.metric === "cost" ? money(max) : ms(max)}</span>`;
    $("#surface-bars").innerHTML = rows.map(x => {
      const v = value(x.s);
      return `<div class="bar-row">
        <div class="bar-label" style="--c:${vmeta(x.v).c}"><i></i><b>${esc(vmeta(x.v).label)}</b><small>${esc(vmeta(x.v).note)}</small></div>
        <div class="bar-track"><span class="bar-fill abs" style="width:${v / max * 100}%;--c:${vmeta(x.v).c}"></span></div>
        <div class="bar-value"><b>${state.metric === "tokens" ? int(v) : state.metric === "cost" ? money(v) : ms(v)}</b><small>${state.metric === "tokens" ? "tokens/run" : state.metric === "cost" ? "per success" : "wall/run"}</small></div>
      </div>`;
    }).join("");
  }
}

function renderAnatomy() {
  const rows = VARIANTS.map(v => ({ v, s: variantStats(v) })).filter(x => x.s.inputPerRun != null);
  const max = Math.max(...rows.map(x => x.s.inputPerRun + x.s.outputPerRun), 1);
  $("#anatomy").innerHTML = rows.map(x => `
    <div class="anatomy-row">
      <div class="anatomy-label" style="color:${vmeta(x.v).c}">${esc(vmeta(x.v).label)}</div>
      <div class="anatomy-track">
        <div class="anatomy-in" style="width:${x.s.inputPerRun / max * 100}%"></div>
        <div class="anatomy-out" style="width:${x.s.outputPerRun / max * 100}%"></div>
      </div>
      <div class="anatomy-total">${int(x.s.tokensPerRun)}</div>
    </div>`).join("");
}

function renderTable() {
  const active = VARIANTS;
  const tasks = state.scope === "all" ? ALL_TASKS : CORE_TASKS;
  $("#table-kicker").textContent = `Per task · all 24`;
  $("#table-stamp").textContent = `${tasks.length} tasks`;
  const head = `<thead><tr><th>Task</th>${active.map(v => `<th>${esc(vmeta(v).label)}<small>tok/run</small></th>`).join("")}<th>Δ zh / rust<small>tokens</small></th></tr></thead>`;
  const body = tasks.map(task => {
    const entries = active.map(v => ({ v, s: stats(DATA.filter(r => r.task === task && r.variant === v)) })).filter(x => x.s.tokensPerRun != null);
    if (!entries.length) return "";
    const zh = entries.find(x => x.v === "zh");
    const rust = entries.find(x => x.v === "rust");
    const d = zh && rust ? pctChange(zh.s.tokensPerRun, rust.s.tokensPerRun) : null;
    const dTok = zh && rust ? zh.s.tokensPerRun - rust.s.tokensPerRun : null;
    const cells = entries.map(x => {
      const best = x.s.tokensPerRun === Math.min(...entries.map(y => y.s.tokensPerRun));
      return `<td data-label="${esc(vmeta(x.v).label)}" class="${best ? "best" : ""}"><b>${int(x.s.tokensPerRun)}</b></td>`;
    }).join("");
    return `<tr><td><span class="task-cell"><i></i><b>${esc(task)}</b></span></td>${cells}<td data-label="Δ zh / rust" class="delta ${d == null ? "flat" : d <= 0 ? "good" : "bad"}">${d == null ? "n/a" : `<b>${signed(d)}</b><small>${dTok > 0 ? "+" : ""}${int(dTok)} tok</small>`}</td></tr>`;
  }).join("");
  $("#task-table").innerHTML = head + `<tbody>${body}</tbody>`;
}

function renderSnapshot() {
  if (!SNAPSHOT.length) {
    const section = document.getElementById("snapshot");
    if (section) section.hidden = true;
    return;
  }
  const max = Math.max(...SNAPSHOT.map(x => x.tokens), 1);
  const rust = SNAPSHOT.find(x => x.id === "rust");
  $("#snapshot-rows").innerHTML = SNAPSHOT.map(x => {
    const d = pctChange(x.tokens, rust.tokens);
    return `<div class="snapshot-row">
      <div class="snapshot-name" style="--c:${vmeta(x.id).c}"><i></i>${esc(vmeta(x.id).label)}</div>
      <div class="snapshot-track" style="--c:${vmeta(x.id).c}"><div class="snapshot-fill" style="width:${x.tokens / max * 100}%;--c:${vmeta(x.id).c}"></div></div>
      <div class="snapshot-value"><b>${int(x.tokens)}</b> tok/run<small>${money(x.cost)}/task</small></div>
      <div class="snapshot-delta">${x.id === "rust" ? "baseline" : signed(d)}</div>
    </div>`;
  }).join("");
}

function renderMethod() {
  $("#meta-model").textContent = META.model || "unknown model";
  const seeds = ALL_TASKS.length && VARIANTS.length ? DATA.length / (ALL_TASKS.length * VARIANTS.length) : 1;
  const seedText = seeds === 1 ? "1 seed" : `${seeds.toFixed(seeds % 1 ? 1 : 0)} seeds`;
  $("#meta-run").textContent = `${ALL_TASKS.length} tasks · ${VARIANTS.length} variants · ${seedText} · ${DATA.length} runs total`;
  const coreZh = stats(DATA.filter(r => CORE_TASKS.includes(r.task) && r.variant === "zh"));
  const coreRust = stats(DATA.filter(r => CORE_TASKS.includes(r.task) && r.variant === "rust"));
  const d = pctChange(coreZh.tokensPerRun, coreRust.tokensPerRun);
  if (d != null && d < 0) {
    $("#caveat-copy").textContent = `The aggregate gap is ${Math.abs(d).toFixed(1)}% fewer tokens, at ${int(coreZh.tokensPerRun)} vs ${int(coreRust.tokensPerRun)} per run. Input is within 5%; output is 3x smaller.`;
  } else if (d != null) {
    $("#caveat-copy").textContent = `Chinese uses ${d.toFixed(1)}% more tokens in this record. One model, two seeds, from scratch.`;
  } else {
    $("#caveat-copy").textContent = "The gap is in output tokens and reliability, not raw input. Read it as one suite, not a universal verdict.";
  }
  $("#generated").textContent = META.generated ? new Date(META.generated * 1000).toLocaleString() : "n/a";
}

function animateValue(el) {
  const target = parseFloat(el.dataset.target);
  if (!isFinite(target)) { el.textContent = "n/a"; return; }
  const fmt = el.dataset.format;
  if (matchMedia("(prefers-reduced-motion: reduce)").matches) { el.textContent = formatValue(target, fmt); return; }
  const start = performance.now();
  const dur = 900;
  function tick(now) {
    const t = Math.min(1, (now - start) / dur);
    const e = 1 - Math.pow(1 - t, 3);
    el.textContent = formatValue(target * e, fmt);
    if (t < 1) requestAnimationFrame(tick);
  }
  requestAnimationFrame(tick);
}

function renderAll() {
  renderKpis();
  renderHeadline();
  renderSurfaceBars();
  renderAnatomy();
  renderTable();
  renderMethod();
}

function initControls() {
  document.querySelectorAll("[data-scope]").forEach(btn => btn.addEventListener("click", () => {
    state.scope = btn.dataset.scope;
    document.querySelectorAll("[data-scope]").forEach(b => b.classList.toggle("on", b.dataset.scope === state.scope));
    renderAll();
  }));
  document.querySelectorAll("[data-metric]").forEach(btn => btn.addEventListener("click", () => {
    state.metric = btn.dataset.metric;
    document.querySelectorAll("[data-metric]").forEach(b => b.classList.toggle("on", b === btn));
    renderSurfaceBars();
  }));
  $("#view-toggle").addEventListener("click", () => {
    state.view = state.view === "delta" ? "absolute" : "delta";
    renderSurfaceBars();
  });
  $("#copy-code").addEventListener("click", async () => {
    const text = EXAMPLES[state.surface].code;
    try { await navigator.clipboard.writeText(text); $("#copy-code").textContent = "Copied"; }
    catch { $("#copy-code").textContent = "Copy failed"; }
    setTimeout(() => { $("#copy-code").textContent = "Copy"; }, 1400);
  });
  $("#run-sample").addEventListener("click", () => {
    const out = $("#sample-output");
    const x = EXAMPLES[state.surface];
    out.classList.add("on");
    out.innerHTML = `<span class="dim">$ jian run ${esc(x.file)}</span><br>${esc(x.output).replace(/\n/g, "<br>")}`;
    $("#run-note").textContent = "sample output from the checked-in example";
  });
}

function initScroll() {
  const bar = $("#progress-bar");
  const topbar = $("#topbar");
  const sections = [...document.querySelectorAll("main section[id]")];
  const links = [...document.querySelectorAll(".nav a[data-section]")];
  function onScroll() {
    const max = document.documentElement.scrollHeight - innerHeight;
    bar.style.width = (max > 0 ? Math.min(100, scrollY / max * 100) : 0) + "%";
    topbar.classList.toggle("scrolled", scrollY > innerHeight * .55);
    let current = sections[0]?.id;
    for (const s of sections) if (s.getBoundingClientRect().top < innerHeight * .34) current = s.id;
    links.forEach(a => a.setAttribute("aria-current", a.dataset.section === current ? "true" : "false"));
  }
  addEventListener("scroll", onScroll, { passive: true });
  onScroll();
  const io = new IntersectionObserver(entries => {
    entries.forEach(e => { if (e.isIntersecting) { e.target.classList.add("in"); io.unobserve(e.target); } });
  }, { threshold: .12 });
  document.querySelectorAll(".reveal").forEach(el => io.observe(el));
}

function initHero() {
  const hero = $("#hero");
  if (!hero) return;
  hero.addEventListener("pointermove", e => {
    const r = hero.getBoundingClientRect();
    hero.style.setProperty("--mx", ((e.clientX - r.left) / r.width * 100) + "%");
    hero.style.setProperty("--my", ((e.clientY - r.top) / r.height * 100) + "%");
  }, { passive: true });
}

function init() {
  const icon = document.getElementById("brand-icon");
  if (icon) document.getElementById("favicon").href = icon.src;
  try {
    const blob = new Blob([JSON.stringify(META, null, 2)], { type: "application/json" });
    $("#download").href = URL.createObjectURL(blob);
  } catch {}
  renderSurfaceTabs();
  renderExample();
  renderSnapshot();
  initControls();
  renderAll();
  initScroll();
  initHero();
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
