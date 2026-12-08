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
    let icon = base64(include_bytes!("../assets/dyan-icon.png"));
    TEMPLATE
        .replace("__DYAN_DATA__", &data)
        .replace("__DYAN_ICON__", &icon)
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

const TEMPLATE: &str = r##"<!doctype html>
<html lang="en" data-theme="ink">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Dyan · language benchmark</title>
<link rel="icon" id="favicon" href="data:,">
<style>
  :root,
  :root[data-theme="ink"] {
    --bg: #070908;
    --bg-deep: #050706;
    --panel: rgba(17, 21, 18, 0.82);
    --panel-solid: #111512;
    --panel-soft: rgba(25, 30, 26, 0.62);
    --line: rgba(244, 239, 230, 0.11);
    --line-strong: rgba(244, 239, 230, 0.2);
    --ink: #f4efe6;
    --muted: #a9aa9f;
    --faint: #71746a;
    --track: rgba(244, 239, 230, 0.075);
    --grid: rgba(244, 239, 230, 0.07);
    --cinnabar: #e14b3f;
    --cinnabar-soft: #ff7b6e;
    --jade: #3fb7a3;
    --jade-soft: #8de4d4;
    --gold: #d5a94b;
    --slate: #9aa3b2;
    --blue: #7c9fff;
    --wash-a: rgba(225, 75, 63, 0.10);
    --wash-b: rgba(63, 183, 163, 0.075);
    --shadow: 0 24px 80px rgba(0, 0, 0, 0.36);
    --accent-ink: #070908;
    --serif: "Songti SC", "SimSun", "Noto Serif CJK SC", Georgia, serif;
    --sans: "Onest", "Bricolage Grotesque", "Segoe UI Variable", "Segoe UI", system-ui, sans-serif;
    --mono: "Cascadia Mono", "IBM Plex Mono", Consolas, monospace;
  }
  :root[data-theme="paper"] {
    --bg: #f2ecdf;
    --bg-deep: #e9e1d1;
    --panel: rgba(255, 251, 242, 0.82);
    --panel-solid: #fffaf1;
    --panel-soft: rgba(250, 243, 231, 0.8);
    --line: rgba(27, 26, 23, 0.13);
    --line-strong: rgba(27, 26, 23, 0.22);
    --ink: #1b1a17;
    --muted: #6d675b;
    --faint: #948c7d;
    --track: rgba(27, 26, 23, 0.075);
    --grid: rgba(27, 26, 23, 0.075);
    --cinnabar: #b9362e;
    --cinnabar-soft: #d95a4f;
    --jade: #1f8f7f;
    --jade-soft: #2bb39f;
    --gold: #a8791e;
    --slate: #657080;
    --blue: #496bd1;
    --wash-a: rgba(185, 54, 46, 0.08);
    --wash-b: rgba(31, 143, 127, 0.07);
    --shadow: 0 24px 70px rgba(58, 48, 30, 0.12);
    --accent-ink: #f7f2e7;
  }
  * { box-sizing: border-box; }
  html { scroll-behavior: smooth; }
  body {
    margin: 0;
    color: var(--ink);
    background:
      radial-gradient(1100px 620px at 82% -12%, var(--wash-a), transparent 62%),
      radial-gradient(900px 560px at -8% 18%, var(--wash-b), transparent 60%),
      linear-gradient(180deg, var(--bg) 0%, var(--bg-deep) 100%);
    background-attachment: fixed;
    font: 15px/1.55 var(--sans);
    min-height: 100vh;
    overflow-x: hidden;
  }
  body::before {
    content: "";
    position: fixed;
    inset: 0;
    pointer-events: none;
    opacity: 0.06;
    background-image:
      repeating-linear-gradient(0deg, transparent 0 3px, var(--ink) 3px 3.5px, transparent 3.5px 7px),
      repeating-linear-gradient(90deg, transparent 0 5px, var(--ink) 5px 5.4px, transparent 5.4px 11px);
    mix-blend-mode: soft-light;
  }
  body::after {
    content: "";
    position: fixed;
    inset: 0;
    pointer-events: none;
    background: radial-gradient(120% 80% at 50% 0%, transparent 55%, rgba(0, 0, 0, 0.18));
  }
  :root[data-theme="paper"] body::after { display: none; }
  ::selection { background: var(--cinnabar); color: #fff; }
  a { color: var(--jade); text-underline-offset: 3px; }
  .wrap { width: min(1240px, calc(100% - 40px)); margin: 0 auto; }
  .masthead {
    display: grid;
    grid-template-columns: 104px minmax(0, 1fr) auto;
    gap: 26px;
    align-items: center;
    padding: 44px 0 30px;
    position: relative;
  }
  .masthead::after {
    content: "";
    position: absolute;
    left: 0; right: 0; bottom: 0;
    height: 1px;
    background: linear-gradient(90deg, transparent, var(--line-strong), transparent);
  }
  .seal {
    width: 104px; height: 104px;
    border-radius: 50%;
    padding: 5px;
    background: conic-gradient(from 140deg, var(--cinnabar), var(--gold), var(--jade), var(--cinnabar));
    box-shadow: 0 0 0 1px var(--line), 0 0 40px rgba(225, 75, 63, 0.16);
    animation: sealIn 900ms cubic-bezier(.2,.8,.2,1) both;
  }
  .seal img {
    width: 100%; height: 100%;
    border-radius: 50%;
    object-fit: cover;
    display: block;
    background: #0a0c0a;
  }
  .eyebrow {
    margin: 0 0 6px;
    color: var(--muted);
    font: 600 10.5px/1.4 var(--mono);
    letter-spacing: .16em;
    text-transform: uppercase;
  }
  h1.display {
    margin: 0;
    font-family: var(--serif);
    font-size: clamp(46px, 8vw, 88px);
    line-height: .88;
    letter-spacing: -.055em;
    font-weight: 600;
  }
  h1.display span {
    color: var(--cinnabar);
    font-size: .5em;
    letter-spacing: 0;
    margin-left: 8px;
    vertical-align: .28em;
  }
  .lede {
    max-width: 740px;
    margin: 13px 0 0;
    color: var(--muted);
    font-size: 15px;
    line-height: 1.6;
  }
  .badges { display: flex; flex-wrap: wrap; gap: 7px; margin-top: 15px; }
  .badge {
    display: inline-flex; align-items: center; gap: 6px;
    padding: 5px 10px;
    border: 1px solid var(--line);
    border-radius: 999px;
    color: var(--muted);
    background: var(--panel-soft);
    font: 500 11px/1.2 var(--mono);
    white-space: nowrap;
  }
  .badge.hot { color: var(--cinnabar-soft); border-color: rgba(225,75,63,.35); background: rgba(225,75,63,.08); }
  .badge.cool { color: var(--jade-soft); border-color: rgba(63,183,163,.35); background: rgba(63,183,163,.08); }
  .badge.gold { color: var(--gold); border-color: rgba(213,169,75,.35); background: rgba(213,169,75,.08); }
  .theme-wrap { display: flex; align-items: center; gap: 10px; align-self: start; padding-top: 6px; }
  .theme-label { color: var(--muted); font: 500 11px/1 var(--mono); }
  .switch {
    width: 46px; height: 26px; border: 1px solid var(--line-strong);
    border-radius: 999px; background: var(--track); position: relative;
    cursor: pointer; padding: 0; transition: background .3s ease, border-color .3s ease;
  }
  .switch::after {
    content: ""; position: absolute; top: 3px; left: 3px; width: 18px; height: 18px;
    border-radius: 50%; background: var(--gold);
    box-shadow: 0 0 14px rgba(213,169,75,.45);
    transition: transform .35s cubic-bezier(.2,.8,.2,1), background .3s ease;
  }
  :root[data-theme="paper"] .switch::after { transform: translateX(20px); background: var(--cinnabar); }
  main { padding: 28px 0 70px; }
  .hero {
    display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 12px;
    margin-bottom: 14px;
  }
  .kpi {
    position: relative; overflow: hidden;
    background: linear-gradient(145deg, var(--panel), var(--panel-soft));
    border: 1px solid var(--line);
    border-radius: 18px;
    padding: 17px 18px 15px;
    box-shadow: var(--shadow);
    backdrop-filter: blur(14px);
    animation: rise .7s cubic-bezier(.2,.8,.2,1) both;
  }
  .kpi::after {
    content: ""; position: absolute; right: -30px; top: -42px;
    width: 120px; height: 120px; border-radius: 50%;
    background: radial-gradient(circle, rgba(225,75,63,.12), transparent 68%);
    pointer-events: none;
  }
  .kpi .k { color: var(--muted); font: 600 10px/1.3 var(--mono); letter-spacing: .12em; text-transform: uppercase; }
  .kpi .v { margin-top: 7px; font-family: var(--serif); font-size: 32px; line-height: 1; letter-spacing: -.03em; }
  .kpi .v small { font: 500 12px/1 var(--mono); color: var(--muted); letter-spacing: 0; margin-left: 4px; }
  .kpi .s { margin-top: 7px; color: var(--muted); font-size: 12px; }
  .kpi.good .v { color: var(--jade-soft); }
  .kpi.warn .v { color: var(--cinnabar-soft); }
  .kpi.gold .v { color: var(--gold); }
  .panel {
    background: linear-gradient(155deg, var(--panel), var(--panel-soft));
    border: 1px solid var(--line);
    border-radius: 22px;
    padding: 20px;
    box-shadow: var(--shadow);
    backdrop-filter: blur(14px);
    animation: rise .8s cubic-bezier(.2,.8,.2,1) both;
    animation-delay: var(--delay, 0ms);
  }
  .panel + .panel { margin-top: 14px; }
  .panel-head { display: flex; align-items: flex-start; justify-content: space-between; gap: 18px; flex-wrap: wrap; }
  .panel h2 { margin: 0; font-family: var(--serif); font-size: 24px; font-weight: 600; letter-spacing: -.02em; }
  .panel .sub { margin: 4px 0 0; color: var(--muted); font-size: 12.5px; }
  .controls { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; justify-content: flex-end; }
  .seg {
    display: inline-flex; padding: 3px; border: 1px solid var(--line);
    border-radius: 999px; background: var(--track);
  }
  .seg button {
    border: 0; background: transparent; color: var(--muted); cursor: pointer;
    padding: 6px 10px; border-radius: 999px; font: 600 11px/1 var(--mono);
    letter-spacing: .02em; transition: background .2s, color .2s, transform .2s;
  }
  .seg button:hover { color: var(--ink); }
  .seg button.active { background: var(--ink); color: var(--accent-ink); box-shadow: 0 2px 12px rgba(0,0,0,.18); }
  .pill {
    border: 1px solid var(--line); background: var(--track); color: var(--muted);
    border-radius: 999px; padding: 7px 11px; cursor: pointer;
    font: 600 11px/1 var(--mono); transition: all .2s;
  }
  .pill:hover { color: var(--ink); border-color: var(--line-strong); }
  .pill.on { color: var(--accent-ink); background: var(--jade); border-color: var(--jade); }
  .range-wrap { display: inline-flex; align-items: center; gap: 7px; color: var(--muted); font: 600 10px/1 var(--mono); }
  .range-wrap input { width: 92px; accent-color: var(--cinnabar); }
  .chips { display: flex; flex-wrap: wrap; gap: 7px; margin: 14px 0 16px; }
  .chip {
    display: inline-flex; align-items: center; gap: 7px; cursor: pointer;
    border: 1px solid var(--line); border-radius: 999px; padding: 5px 10px;
    color: var(--muted); background: var(--panel-soft); font: 600 11px/1 var(--mono);
    transition: border-color .2s, color .2s, transform .2s;
    user-select: none;
  }
  .chip:hover { transform: translateY(-1px); color: var(--ink); }
  .chip input { display: none; }
  .chip .dot { width: 7px; height: 7px; border-radius: 50%; background: var(--c); box-shadow: 0 0 9px var(--c); }
  .chip:has(input:not(:checked)) { opacity: .38; }
  .delta-chart { display: grid; gap: 11px; margin-top: 16px; }
  .delta-row { display: grid; grid-template-columns: 130px minmax(0,1fr) 86px; gap: 12px; align-items: center; }
  .delta-label { display: flex; align-items: center; gap: 8px; min-width: 0; }
  .delta-label .dot { width: 8px; height: 8px; border-radius: 50%; background: var(--c); flex: 0 0 auto; box-shadow: 0 0 10px var(--c); }
  .delta-label b { font-weight: 650; font-size: 13px; white-space: nowrap; }
  .delta-label small { color: var(--faint); font: 500 9.5px/1 var(--mono); white-space: nowrap; }
  .delta-track {
    position: relative; height: 20px; border-radius: 999px;
    background: var(--track); border: 1px solid var(--line); overflow: hidden;
  }
  .delta-track::before {
    content: ""; position: absolute; left: 50%; top: -3px; bottom: -3px;
    width: 1px; background: var(--line-strong); z-index: 2;
  }
  .delta-fill {
    position: absolute; top: 4px; bottom: 4px; border-radius: 999px;
    width: 0; transition: width .9s cubic-bezier(.2,.8,.2,1);
    animation: grow .9s cubic-bezier(.2,.8,.2,1) both;
  }
  .delta-fill.neg { right: 50%; background: linear-gradient(90deg, var(--jade), var(--jade-soft)); }
  .delta-fill.pos { left: 50%; background: linear-gradient(90deg, var(--cinnabar), var(--cinnabar-soft)); }
  .delta-value { text-align: right; font: 600 12px/1 var(--mono); font-variant-numeric: tabular-nums; white-space: nowrap; }
  .delta-value.good { color: var(--jade-soft); }
  .delta-value.bad { color: var(--cinnabar-soft); }
  .delta-value.zero { color: var(--muted); }
  .chart-axis { display: flex; justify-content: space-between; color: var(--faint); font: 500 9.5px/1 var(--mono); padding: 0 130px 0 142px; margin-top: -3px; }
  .dot-chart { display: grid; gap: 8px; margin-top: 16px; }
  .dot-row { display: grid; grid-template-columns: 130px minmax(0,1fr) 86px; gap: 12px; align-items: center; }
  .dot-track {
    position: relative; height: 32px; border-radius: 8px;
    background: var(--track); border: 1px solid var(--line);
  }
  .dot-track .base { position: absolute; top: 0; bottom: 0; width: 1px; background: var(--line-strong); }
  .dot {
    position: absolute; top: 50%; width: 14px; height: 14px; border-radius: 50%;
    transform: translate(-50%, -50%); background: var(--c);
    border: 2px solid var(--panel-solid); box-shadow: 0 0 0 1px var(--c), 0 0 18px color-mix(in srgb, var(--c) 55%, transparent);
    transition: left .9s cubic-bezier(.2,.8,.2,1), transform .2s;
    animation: dotPop .65s cubic-bezier(.2,.8,.2,1) both;
    cursor: default;
  }
  .dot:hover { transform: translate(-50%, -50%) scale(1.35); }
  .dot .tip {
    position: absolute; bottom: 18px; left: 50%; transform: translateX(-50%);
    background: var(--panel-solid); border: 1px solid var(--line); border-radius: 8px;
    padding: 5px 7px; color: var(--ink); font: 500 10px/1.3 var(--mono);
    white-space: nowrap; opacity: 0; pointer-events: none; transition: opacity .2s;
  }
  .dot:hover .tip { opacity: 1; }
  .task-grid { display: grid; grid-template-columns: minmax(0, 1.1fr) minmax(0, .9fr); gap: 14px; margin-top: 14px; }
  .dumb-chart { display: grid; gap: 7px; margin-top: 14px; }
  .dumb-row { display: grid; grid-template-columns: 120px minmax(0,1fr) 68px; gap: 10px; align-items: center; }
  .dumb-task { color: var(--muted); font: 500 10.5px/1.2 var(--mono); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .dumb-track { position: relative; height: 24px; border-radius: 7px; background: var(--track); border: 1px solid var(--line); }
  .dumb-line { position: absolute; top: 50%; height: 2px; transform: translateY(-50%); border-radius: 999px; background: var(--line-strong); }
  .dumb-dot {
    position: absolute; top: 50%; width: 11px; height: 11px; border-radius: 50%;
    transform: translate(-50%,-50%); background: var(--c);
    border: 2px solid var(--panel-solid); box-shadow: 0 0 0 1px var(--c);
    animation: dotPop .55s cubic-bezier(.2,.8,.2,1) both;
  }
  .dumb-delta { text-align: right; font: 600 10px/1 var(--mono); white-space: nowrap; }
  .dumb-delta.good { color: var(--jade-soft); }
  .dumb-delta.bad { color: var(--cinnabar-soft); }
  .table-scroll { overflow-x: auto; -webkit-overflow-scrolling: touch; }
  .matrix { width: 100%; min-width: 560px; border-collapse: collapse; font-size: 12px; margin-top: 12px; }
  .matrix th, .matrix td { padding: 8px 7px; border-bottom: 1px solid var(--line); text-align: right; font-variant-numeric: tabular-nums; }
  .matrix th:first-child, .matrix td:first-child { text-align: left; }
  .matrix th { color: var(--faint); font: 600 9px/1.2 var(--mono); letter-spacing: .08em; text-transform: uppercase; }
  .matrix td { font: 500 11px/1.2 var(--mono); color: var(--muted); }
  .matrix tr:hover td { background: rgba(244,239,230,.025); }
  .matrix .best { color: var(--jade-soft); font-weight: 700; }
  .matrix .delta-cell { font-weight: 700; }
  .matrix .delta-cell.good { color: var(--jade-soft); }
  .matrix .delta-cell.bad { color: var(--cinnabar-soft); }
  .stack-chart { display: grid; gap: 10px; margin-top: 14px; }
  .stack-row { display: grid; grid-template-columns: 92px minmax(0,1fr) 70px; gap: 10px; align-items: center; }
  .stack-label { display: flex; align-items: center; gap: 7px; font: 600 11px/1 var(--mono); color: var(--muted); }
  .stack-label .dot { width: 7px; height: 7px; border-radius: 50%; background: var(--c); }
  .stack-track { height: 18px; border-radius: 999px; overflow: hidden; background: var(--track); border: 1px solid var(--line); display: flex; }
  .stack-in { height: 100%; background: linear-gradient(90deg, var(--cinnabar), var(--cinnabar-soft)); }
  .stack-out { height: 100%; background: linear-gradient(90deg, var(--jade), var(--jade-soft)); }
  .stack-total { text-align: right; font: 600 10px/1 var(--mono); color: var(--muted); }
  .legend { display: flex; flex-wrap: wrap; gap: 12px; color: var(--faint); font: 500 10px/1 var(--mono); margin-top: 10px; }
  .legend span { display: inline-flex; align-items: center; gap: 5px; }
  .legend i { width: 8px; height: 8px; border-radius: 2px; display: inline-block; }
  .scatter {
    position: relative; height: 230px; margin-top: 30px; border-left: 1px solid var(--line); border-bottom: 1px solid var(--line);
    background-image: linear-gradient(var(--grid) 1px, transparent 1px), linear-gradient(90deg, var(--grid) 1px, transparent 1px);
    background-size: 25% 25%;
  }
  .scatter .axis-x, .scatter .axis-y { position: absolute; color: var(--faint); font: 500 9px/1 var(--mono); white-space: nowrap; }
  .scatter .axis-x { right: 0; bottom: -18px; }
  .scatter .axis-y { left: 0; top: -18px; }
  .scatter-dot {
    position: absolute; width: 13px; height: 13px; border-radius: 50%;
    transform: translate(-50%, 50%); background: var(--c);
    border: 2px solid var(--panel-solid); box-shadow: 0 0 0 1px var(--c), 0 0 18px color-mix(in srgb, var(--c) 45%, transparent);
    transition: left .9s cubic-bezier(.2,.8,.2,1), bottom .9s cubic-bezier(.2,.8,.2,1);
  }
  .scatter-dot b { position: absolute; left: 14px; top: -3px; color: var(--muted); font: 600 9px/1 var(--mono); white-space: nowrap; }
  .details { border-top: 1px solid var(--line); margin-top: 14px; padding-top: 12px; }
  .details summary { cursor: pointer; color: var(--muted); font: 600 10px/1 var(--mono); letter-spacing: .08em; text-transform: uppercase; }
  .runs-table { width: 100%; min-width: 640px; border-collapse: collapse; font-size: 11px; margin-top: 10px; }
  .runs-table th, .runs-table td { padding: 6px; border-bottom: 1px solid var(--line); text-align: right; font-variant-numeric: tabular-nums; }
  .runs-table th:first-child, .runs-table td:first-child, .runs-table th:nth-child(2), .runs-table td:nth-child(2) { text-align: left; }
  .runs-table th { color: var(--faint); font: 600 9px/1.2 var(--mono); }
  .runs-table td { color: var(--muted); font-family: var(--mono); }
  .runs-table .ok { color: var(--jade-soft); }
  .runs-table .bad { color: var(--cinnabar-soft); }
  .note { color: var(--muted); font-size: 12px; line-height: 1.6; }
  .note strong { color: var(--ink); }
  .caveats { display: grid; grid-template-columns: repeat(3, minmax(0,1fr)); gap: 12px; }
  .caveat { border: 1px solid var(--line); border-radius: 14px; padding: 13px; background: var(--panel-soft); }
  .caveat .eyebrow { margin-bottom: 4px; }
  .caveat p { margin: 0; color: var(--muted); font-size: 12px; line-height: 1.55; }
  .caveat p strong { color: var(--ink); }
  .foot { display: flex; flex-wrap: wrap; justify-content: space-between; gap: 12px; color: var(--faint); font: 500 10.5px/1.5 var(--mono); padding-top: 18px; }
  .banner {
    border: 1px solid var(--line); border-radius: 14px; padding: 11px 14px;
    background: var(--panel-soft); color: var(--muted); font-size: 12px;
    margin-bottom: 14px; line-height: 1.55;
  }
  .banner strong { color: var(--ink); }
  .banner.live { border-color: rgba(63,183,163,.28); background: rgba(63,183,163,.06); }
  .banner.warn { border-color: rgba(225,75,63,.28); background: rgba(225,75,63,.06); }
  .empty { color: var(--muted); padding: 16px 0; }
  .sr-only { position: absolute; width: 1px; height: 1px; padding: 0; margin: -1px; overflow: hidden; clip: rect(0,0,0,0); border: 0; }
  @keyframes rise { from { opacity: 0; transform: translateY(12px); } to { opacity: 1; transform: translateY(0); } }
  @keyframes sealIn { from { opacity: 0; transform: rotate(-8deg) scale(.82); } to { opacity: 1; transform: rotate(0) scale(1); } }
  @keyframes grow { from { width: 0; } }
  @keyframes dotPop {
    from { opacity: 0; transform: translate(-50%, -50%) scale(.2); }
    to { opacity: 1; transform: translate(-50%, -50%) scale(1); }
  }
  @keyframes shimmer { 0% { background-position: 200% 0; } 100% { background-position: -200% 0; } }
  @media (max-width: 980px) {
    .masthead { grid-template-columns: 78px 1fr; }
    .theme-wrap { grid-column: 1 / -1; justify-self: end; padding-top: 0; }
    .seal { width: 78px; height: 78px; }
    .hero { grid-template-columns: repeat(2, minmax(0,1fr)); }
    .task-grid, .caveats { grid-template-columns: 1fr; }
  }
  @media (max-width: 660px) {
    .wrap { width: min(100% - 24px, 1240px); }
    .masthead { padding-top: 26px; }
    h1.display { font-size: 52px; }
    .hero { grid-template-columns: 1fr; }
    .delta-row, .dot-row { grid-template-columns: 90px minmax(0,1fr) 68px; gap: 8px; }
    .delta-label small { display: none; }
    .chart-axis { padding: 0 90px 0 98px; }
    .controls { justify-content: flex-start; }
    .dumb-row { grid-template-columns: 92px minmax(0,1fr) 56px; }
  }
  @media (prefers-reduced-motion: reduce) {
    *, *::before, *::after { animation-duration: .01ms !important; animation-iteration-count: 1 !important; transition-duration: .01ms !important; }
  }
</style>
</head>
<body>
<header class="wrap masthead">
  <div class="seal"><img id="brand-icon" src="data:image/png;base64,__DYAN_ICON__" alt="Dyan icon"></div>
  <div>
    <p class="eyebrow">A small language that compiles to Rust</p>
    <h1 class="display">Dyan <span>言</span></h1>
    <p class="lede">A checked, multi-surface front end for AI-written Rust. The benchmark below compares the Chinese, English and hybrid surfaces against plain Rust under DeepSeek V4.1 Flash with thinking disabled.</p>
    <div class="badges" id="hero-badges"></div>
  </div>
  <div class="theme-wrap">
    <span class="theme-label" id="theme-label">墨 ink</span>
    <button class="switch" id="theme-toggle" type="button" aria-label="Toggle light and dark theme"></button>
  </div>
</header>

<main class="wrap">
  <div id="provenance" class="banner"></div>
  <section class="hero" id="hero"></section>

  <section class="panel" style="--delay:80ms">
    <div class="panel-head">
      <div>
        <p class="eyebrow">Surface comparison</p>
        <h2 id="surface-title">Cost per successful task</h2>
        <p class="sub">Lower is better. The default view shows the difference against Rust, so small gaps stay readable.</p>
      </div>
      <div class="controls">
        <div class="seg" id="metric-buttons">
          <button type="button" data-metric="cost" class="active">Cost</button>
          <button type="button" data-metric="tokens">Tokens</button>
          <button type="button" data-metric="time">Time</button>
        </div>
        <button class="pill on" id="view-toggle" type="button">Δ vs Rust</button>
        <label class="range-wrap" title="Zoom the absolute chart">Zoom <input id="zoom" type="range" min="0" max="40" value="12"><span id="zoom-val">12%</span></label>
      </div>
    </div>
    <div class="chips" id="variant-chips"></div>
    <div id="surface-chart" class="delta-chart"></div>
    <div class="chart-axis" id="surface-axis"></div>
    <p class="note" id="surface-note"></p>
  </section>

  <div class="task-grid">
    <section class="panel" style="--delay:160ms">
      <div class="panel-head">
        <div>
          <p class="eyebrow">Per task · dumbbell</p>
          <h2>Where the gap comes from</h2>
          <p class="sub">Each row is a task. The line spans the active surfaces; the delta is Chinese vs Rust.</p>
        </div>
      </div>
      <div class="dumb-chart" id="task-chart"></div>
      <div class="legend" id="task-legend"></div>
    </section>

    <section class="panel" style="--delay:220ms">
      <div class="panel-head">
        <div>
          <p class="eyebrow">Token anatomy</p>
          <h2>Input vs output</h2>
          <p class="sub">No reasoning is billed in this run. Most tokens are the prompt and generated source.</p>
        </div>
      </div>
      <div class="stack-chart" id="token-chart"></div>
      <div class="legend">
        <span><i style="background:var(--cinnabar)"></i> input</span>
        <span><i style="background:var(--jade)"></i> output</span>
      </div>
    </section>
  </div>

  <section class="panel" style="--delay:280ms">
    <div class="panel-head">
      <div>
        <p class="eyebrow">Per task · matrix</p>
        <h2>All surfaces, every task</h2>
        <p class="sub">Tokens per run. Green is the cheapest active surface for that task; the delta column is Chinese vs Rust.</p>
      </div>
    </div>
    <div class="table-scroll"><table class="matrix" id="task-matrix"></table></div>
  </section>

  <div class="task-grid">
    <section class="panel" style="--delay:340ms">
      <div class="panel-head">
        <div>
          <p class="eyebrow">Speed vs cost</p>
          <h2>The trade-off</h2>
          <p class="sub">Wall time includes Rust compilation. Bubble labels follow the surface.</p>
        </div>
      </div>
      <div class="scatter" id="scatter"></div>
    </section>

    <section class="panel" style="--delay:400ms">
      <div class="panel-head">
        <div>
          <p class="eyebrow">Method</p>
          <h2>What this run is</h2>
        </div>
      </div>
      <div class="caveats">
        <div class="caveat">
          <p class="eyebrow">Model</p>
          <p><strong id="meta-model">—</strong><br><span id="meta-date">—</span></p>
        </div>
        <div class="caveat">
          <p class="eyebrow">Mode</p>
          <p><strong>Thinking off</strong><br>Compact prompt. Chinese uses task templates; English/hybrid use the generic compact prompt.</p>
        </div>
        <div class="caveat">
          <p class="eyebrow">Caveat</p>
          <p>The Chinese win is <strong>template-assisted</strong>. The from-scratch path is reliable but not cheaper than Rust. Treat the gap as small.</p>
        </div>
      </div>
      <details class="details">
        <summary>Raw runs</summary>
        <div class="table-scroll"><table class="runs-table" id="runs-table"></table></div>
      </details>
    </section>
  </div>

  <p class="foot">
    <span><a id="download" download="dyan-benchmark.json">Download embedded data</a> · generated <span id="generated"></span></span>
    <span>Dyan · checked Rust for AI-written programs</span>
  </p>
</main>

<script id="dyan-data" type="application/json">__DYAN_DATA__</script>
<script>
const META = JSON.parse(document.getElementById("dyan-data").textContent);
const DATA = META.records;
const VARIANTS = [...new Set(DATA.map(r => r.variant))];
const TASKS = [...new Set(DATA.map(r => r.task))].sort();
const V = {
  zh:   { label: "中文",   en: "Chinese", note: "compact · templates", color: "var(--cinnabar)", dot: "#e14b3f" },
  en:   { label: "English",en: "English", note: "compact",           color: "var(--jade)",     dot: "#3fb7a3" },
  hy:   { label: "Hybrid", en: "Hybrid",  note: "compact",           color: "var(--gold)",     dot: "#d5a94b" },
  rust: { label: "Rust",   en: "Rust",    note: "single file",       color: "var(--slate)",    dot: "#9aa3b2" }
};
const vmeta = v => V[v] || { label: v, en: v, note: "", color: "var(--slate)", dot: "#9aa3b2" };
const $ = s => document.querySelector(s);
const esc = s => String(s).replace(/[&<>"']/g, c => ({"&":"&amp;","<":"&lt;",">":"&gt;","\"":"&quot;","'":"&#39;"}[c]));
const state = { metric: "cost", view: "delta", active: new Set(VARIANTS), zoom: 12 };
const money = n => n == null ? "n/a" : "$" + n.toFixed(6);
const int = n => n == null ? "n/a" : Math.round(n).toLocaleString();
const pct = n => n == null ? "n/a" : (n * 100).toFixed(0) + "%";
const ms = n => n == null ? "n/a" : (n / 1000).toFixed(2) + "s";
const signed = n => (n > 0 ? "+" : "") + n.toFixed(2) + "%";

function stats(rs) {
  const runs = rs.length;
  const successes = rs.filter(r => r.success).length;
  const first = rs.filter(r => r.success && r.attempts === 1).length;
  const cost = rs.reduce((a, r) => a + (r.cost_usd || 0), 0);
  const tokens = rs.reduce((a, r) => a + (r.input_tokens || 0) + (r.output_tokens || 0), 0);
  const input = rs.reduce((a, r) => a + (r.input_tokens || 0), 0);
  const output = rs.reduce((a, r) => a + (r.output_tokens || 0), 0);
  const elapsed = rs.reduce((a, r) => a + (r.elapsed_ms || 0), 0);
  const attempts = rs.reduce((a, r) => a + (r.attempts || 0), 0);
  return {
    runs, successes, first, cost, tokens, input, output, elapsed, attempts,
    passRate: runs ? successes / runs : null,
    pass1: runs ? first / runs : null,
    costPerSuccess: successes ? cost / successes : null,
    tokensPerRun: runs ? tokens / runs : null,
    inputPerRun: runs ? input / runs : null,
    outputPerRun: runs ? output / runs : null,
    timePerRun: runs ? elapsed / runs : null,
    attemptsPerRun: runs ? attempts / runs : null
  };
}

function allStats() { return stats(DATA); }
function subset(v) { return DATA.filter(r => r.variant === v); }
function activeVariants() { return VARIANTS.filter(v => state.active.has(v)); }
function baselineStats() { return subset("rust").length ? stats(subset("rust")) : null; }

function metricValue(s, metric) {
  if (metric === "cost") return s.costPerSuccess;
  if (metric === "tokens") return s.tokensPerRun;
  return s.timePerRun;
}
function metricLabel(metric) {
  if (metric === "cost") return "cost per success";
  if (metric === "tokens") return "tokens per run";
  return "wall time per run";
}
function metricFmt(v, metric) {
  if (v == null) return "n/a";
  if (metric === "cost") return money(v);
  if (metric === "tokens") return int(v);
  return ms(v);
}

function renderProvenance() {
  const b = $("#provenance");
  const isAgent = META.provider === "agent";
  b.className = "banner " + (isAgent ? "live" : META.provider === "mock" ? "warn" : "");
  const mode = META.model.includes("no-think") ? "thinking disabled" : "thinking on";
  b.innerHTML = isAgent
    ? `<strong>Agent session data</strong> · ${esc(META.model)} · ${mode} · ${esc(META.provider)} · real DeepSeek tokens. Dyan zh runs use task skeletons; see <a href="RESULTS.md#11-final-no-think-compact-chinese-benchmark-10-tasks-2-seeds">RESULTS §11</a>.`
    : META.provider === "mock"
      ? `<strong>Mock data</strong> · checked-in fixtures. This page validates the pipeline; it is not a model benchmark.`
      : `<strong>Live API results</strong> · ${esc(META.model)} · cost is estimated from configured token prices.`;
  $("#meta-model").textContent = META.model;
  $("#meta-date").textContent = new Date(META.generated * 1000).toLocaleString();
  $("#generated").textContent = new Date(META.generated * 1000).toLocaleString();
}

function renderHero() {
  const a = allStats();
  const active = activeVariants();
  const ranked = active.map(v => ({ v, s: stats(subset(v)) })).filter(x => x.s.costPerSuccess != null)
    .sort((x, y) => x.s.costPerSuccess - y.s.costPerSuccess);
  const best = ranked[0];
  const base = baselineStats();
  const delta = best && base && best.v !== "rust" ? (best.s.costPerSuccess - base.costPerSuccess) / base.costPerSuccess * 100 : null;
  const cards = [
    ["Cheapest surface", best ? vmeta(best.v).label : "n/a", best ? `${money(best.s.costPerSuccess)} per success` : "no data", best ? "gold" : ""],
    ["Δ vs Rust", delta == null ? "n/a" : signed(delta), delta == null ? "Rust baseline" : "negative is cheaper", delta != null && delta <= 0 ? "good" : "warn"],
    ["Pass@1", pct(a.pass1), `${a.first}/${a.runs} first try`, a.pass1 === 1 ? "good" : ""],
    ["Runs", int(a.runs), `${TASKS.length} tasks · ${a.runs / TASKS.length / VARIANTS.length} seeds · ${VARIANTS.length} surfaces`, ""]
  ];
  $("#hero").innerHTML = cards.map(([k, v, s, cls], i) => `
    <article class="kpi ${cls}" style="animation-delay:${i * 70}ms">
      <div class="k">${esc(k)}</div>
      <div class="v">${esc(v)}</div>
      <div class="s">${esc(s)}</div>
    </article>`).join("");
  $("#hero-badges").innerHTML = [
    `<span class="badge cool">thinking off</span>`,
    `<span class="badge gold">zh compact + templates</span>`,
    `<span class="badge">${TASKS.length} tasks × 2 seeds</span>`,
    `<span class="badge">${esc(META.model)}</span>`
  ].join("");
}

function renderChips() {
  $("#variant-chips").innerHTML = VARIANTS.map(v => `
    <label class="chip" style="--c:${vmeta(v).dot}">
      <input type="checkbox" data-variant="${esc(v)}" ${state.active.has(v) ? "checked" : ""}>
      <span class="dot"></span>${esc(vmeta(v).label)} <small>${esc(vmeta(v).note)}</small>
    </label>`).join("");
  document.querySelectorAll("[data-variant]").forEach(cb => cb.addEventListener("change", () => {
    if (cb.checked) state.active.add(cb.dataset.variant); else state.active.delete(cb.dataset.variant);
    renderAll();
  }));
}

function renderSurface() {
  const active = activeVariants();
  const base = baselineStats();
  const title = $("#surface-title");
  title.textContent = state.metric === "cost" ? "Cost per successful task" : state.metric === "tokens" ? "Tokens per run" : "Wall time per run";
  $("#view-toggle").textContent = state.view === "delta" ? "Δ vs Rust" : "Absolute";
  const entries = active.map(v => ({ v, s: stats(subset(v)) })).filter(x => metricValue(x.s, state.metric) != null);
  const chart = $("#surface-chart");
  const axis = $("#surface-axis");
  if (!entries.length) { chart.innerHTML = `<div class="empty">No runs match these filters.</div>`; axis.innerHTML = ""; return; }
  if (state.view === "delta" && base) {
    const baseVal = metricValue(base, state.metric);
    const rows = entries.map(x => {
      const val = metricValue(x.s, state.metric);
      const d = (val - baseVal) / baseVal * 100;
      return { ...x, val, d };
    });
    const max = Math.max(4, ...rows.map(r => Math.abs(r.d)));
    chart.innerHTML = rows.map(r => {
      const w = Math.min(100, Math.abs(r.d) / max * 50);
      const cls = Math.abs(r.d) < 0.005 ? "zero" : (r.d < 0 ? "good" : "bad");
      return `<div class="delta-row">
        <div class="delta-label" style="--c:${vmeta(r.v).dot}"><span class="dot"></span><b>${esc(vmeta(r.v).label)}</b><small>${esc(vmeta(r.v).note)}</small></div>
        <div class="delta-track"><div class="delta-fill ${r.d < 0 ? "neg" : "pos"}" style="width:${w}%"></div></div>
        <div class="delta-value ${cls}">${r.v === "rust" ? "baseline" : signed(r.d)}<br><small>${metricFmt(r.val, state.metric)}</small></div>
      </div>`;
    }).join("");
    axis.innerHTML = `<span>−${max.toFixed(1)}%</span><span>Rust</span><span>+${max.toFixed(1)}%</span>`;
    $("#surface-note").innerHTML = `Difference against Rust for <strong>${metricLabel(state.metric)}</strong>. Negative is better. The bar scale is relative, so a 1–2% gap is still visible.`;
  } else {
    const vals = entries.map(x => metricValue(x.s, state.metric)).filter(v => v != null);
    let lo = Math.min(...vals), hi = Math.max(...vals);
    if (lo === hi) { lo *= 0.95; hi *= 1.05; }
    const pad = (hi - lo) * (state.zoom / 100) + (hi - lo) * 0.08;
    lo -= pad; hi += pad;
    const baseVal = base ? metricValue(base, state.metric) : null;
    const pos = v => (v - lo) / (hi - lo) * 100;
    chart.innerHTML = entries.map(x => {
      const v = metricValue(x.s, state.metric);
      return `<div class="dot-row">
        <div class="delta-label" style="--c:${vmeta(x.v).dot}"><span class="dot"></span><b>${esc(vmeta(x.v).label)}</b><small>${esc(vmeta(x.v).note)}</small></div>
        <div class="dot-track">${baseVal != null ? `<span class="base" style="left:${pos(baseVal)}%"></span>` : ""}<span class="dot" style="left:${pos(v)}%;--c:${vmeta(x.v).dot}"><span class="tip">${metricFmt(v, state.metric)}</span></span></div>
        <div class="delta-value">${metricFmt(v, state.metric)}</div>
      </div>`;
    }).join("");
    axis.innerHTML = `<span>${metricFmt(lo, state.metric)}</span><span>${baseVal != null ? "Rust marker" : ""}</span><span>${metricFmt(hi, state.metric)}</span>`;
    $("#surface-note").innerHTML = `Absolute <strong>${metricLabel(state.metric)}</strong>. Use Zoom to spread small differences; the dashed marker is Rust.`;
  }
}

function renderTasks() {
  const active = activeVariants();
  const base = subset("rust");
  const rows = TASKS.map(task => {
    const entries = active.map(v => ({ v, s: stats(DATA.filter(r => r.task === task && r.variant === v)) }))
      .map(x => ({ ...x, val: metricValue(x.s, state.metric) })).filter(x => x.val != null);
    if (!entries.length) return "";
    const vals = entries.map(x => x.val);
    let lo = Math.min(...vals), hi = Math.max(...vals);
    if (lo === hi) { lo *= 0.97; hi *= 1.03; }
    const pad = (hi - lo) * (state.zoom / 100) + (hi - lo) * 0.08;
    lo -= pad; hi += pad;
    const pos = v => (v - lo) / (hi - lo) * 100;
    const zh = entries.find(x => x.v === "zh");
    const rust = entries.find(x => x.v === "rust");
    const d = zh && rust ? (zh.val - rust.val) / rust.val * 100 : null;
    const dots = entries.map(x => `<span class="dumb-dot" style="left:${pos(x.val)}%;--c:${vmeta(x.v).dot}" title="${esc(vmeta(x.v).label)} ${metricFmt(x.val, state.metric)}"></span>`).join("");
    const lineLo = Math.min(...entries.map(x => pos(x.val)));
    const lineHi = Math.max(...entries.map(x => pos(x.val)));
    return `<div class="dumb-row">
      <div class="dumb-task">${esc(task)}</div>
      <div class="dumb-track"><span class="dumb-line" style="left:${lineLo}%;width:${lineHi - lineLo}%"></span>${dots}</div>
      <div class="dumb-delta ${d == null ? "" : d <= 0 ? "good" : "bad"}">${d == null ? "" : signed(d)}</div>
    </div>`;
  }).join("");
  $("#task-chart").innerHTML = rows || `<div class="empty">No runs match these filters.</div>`;
  $("#task-legend").innerHTML = active.map(v => `<span><i style="background:${vmeta(v).dot}"></i>${esc(vmeta(v).label)}</span>`).join("") + `<span>delta = zh vs rust</span>`;
}

function renderMatrix() {
  const active = activeVariants();
  const head = `<thead><tr><th>Task</th>${active.map(v => `<th>${esc(vmeta(v).label)}</th>`).join("")}<th>Δ zh/rust</th></tr></thead>`;
  const body = TASKS.map(task => {
    const vals = active.map(v => stats(DATA.filter(r => r.task === task && r.variant === v)).tokensPerRun);
    const known = vals.filter(v => v != null);
    const min = Math.min(...known);
    const zh = stats(DATA.filter(r => r.task === task && r.variant === "zh")).tokensPerRun;
    const rust = stats(DATA.filter(r => r.task === task && r.variant === "rust")).tokensPerRun;
    const d = zh != null && rust != null ? (zh - rust) / rust * 100 : null;
    return `<tr><td>${esc(task)}</td>${vals.map(v => `<td class="${v === min ? "best" : ""}">${v == null ? "—" : int(v)}</td>`).join("")}
      <td class="delta-cell ${d == null ? "" : d <= 0 ? "good" : "bad"}">${d == null ? "—" : signed(d)}</td></tr>`;
  }).join("");
  $("#task-matrix").innerHTML = head + `<tbody>${body}</tbody>`;
}

function renderTokens() {
  const active = activeVariants();
  const rows = active.map(v => ({ v, s: stats(subset(v)) }));
  const max = Math.max(...rows.map(r => r.s.inputPerRun + r.s.outputPerRun), 1);
  $("#token-chart").innerHTML = rows.map(r => {
    const total = r.s.inputPerRun + r.s.outputPerRun;
    const inw = r.s.inputPerRun / max * 100;
    const outw = r.s.outputPerRun / max * 100;
    return `<div class="stack-row">
      <div class="stack-label" style="--c:${vmeta(r.v).dot}"><span class="dot"></span>${esc(vmeta(r.v).label)}</div>
      <div class="stack-track"><div class="stack-in" style="width:${inw}%"></div><div class="stack-out" style="width:${outw}%"></div></div>
      <div class="stack-total">${int(total)}</div>
    </div>`;
  }).join("");
}

function renderScatter() {
  const active = activeVariants();
  const rows = active.map(v => ({ v, s: stats(subset(v)) })).filter(x => x.s.timePerRun && x.s.costPerSuccess);
  if (!rows.length) { $("#scatter").innerHTML = ""; return; }
  const xs = rows.map(r => r.s.timePerRun), ys = rows.map(r => r.s.costPerSuccess);
  let xlo = Math.min(...xs), xhi = Math.max(...xs), ylo = Math.min(...ys), yhi = Math.max(...ys);
  if (xlo === xhi) { xlo *= .98; xhi *= 1.02; }
  if (ylo === yhi) { ylo *= .98; yhi *= 1.02; }
  const padX = (xhi - xlo) * .18, padY = (yhi - ylo) * .18;
  xlo -= padX; xhi += padX; ylo -= padY; yhi += padY;
  const ex = n => (n - xlo) / (xhi - xlo) * 84 + 8;
  const ey = n => (n - ylo) / (yhi - ylo) * 78 + 8;
  $("#scatter").innerHTML = rows.map(r => `<span class="scatter-dot" style="left:${ex(r.s.timePerRun)}%;bottom:${ey(r.s.costPerSuccess)}%;--c:${vmeta(r.v).dot}"><b>${esc(vmeta(r.v).label)}</b></span>`).join("")
    + `<span class="axis-x">time ${ms(xlo)} → ${ms(xhi)}</span><span class="axis-y">cost ${money(ylo)} ↑</span>`;
}

function renderRuns() {
  const active = activeVariants();
  const rows = DATA.filter(r => active.has(r.variant)).slice().sort((a, b) => a.task.localeCompare(b.task) || a.variant.localeCompare(b.variant) || a.run - b.run);
  $("#runs-table").innerHTML = `<thead><tr><th>Task</th><th>Surface</th><th>Run</th><th>Pass</th><th>Attempts</th><th>Tokens</th><th>Cost</th><th>Time</th></tr></thead><tbody>` +
    rows.map(r => `<tr><td>${esc(r.task)}</td><td>${esc(vmeta(r.variant).label)}</td><td>${r.run}</td><td class="${r.success ? "ok" : "bad"}">${r.success ? "pass" : "fail"}</td><td>${r.attempts}</td><td>${int(r.input_tokens + r.output_tokens)}</td><td>${money(r.cost_usd)}</td><td>${ms(r.elapsed_ms)}</td></tr>`).join("") + `</tbody>`;
}

function renderAll() {
  renderHero();
  renderSurface();
  renderTasks();
  renderMatrix();
  renderTokens();
  renderScatter();
  renderRuns();
}

function setTheme(theme) {
  document.documentElement.dataset.theme = theme;
  localStorage.setItem("dyan-theme", theme);
  $("#theme-label").textContent = theme === "paper" ? "紙 paper" : "墨 ink";
}

function init() {
  const icon = document.getElementById("brand-icon");
  document.getElementById("favicon").href = icon.src;
  const params = new URLSearchParams(location.search);
  const requested = params.get("theme");
  const saved = requested === "paper" || requested === "ink" ? requested : (localStorage.getItem("dyan-theme") || "ink");
  setTheme(saved);
  $("#theme-toggle").addEventListener("click", () => setTheme(document.documentElement.dataset.theme === "paper" ? "ink" : "paper"));
  $("#view-toggle").addEventListener("click", () => {
    state.view = state.view === "delta" ? "absolute" : "delta";
    $("#view-toggle").classList.toggle("on", state.view === "delta");
    renderSurface();
  });
  document.querySelectorAll("[data-metric]").forEach(btn => btn.addEventListener("click", () => {
    state.metric = btn.dataset.metric;
    document.querySelectorAll("[data-metric]").forEach(b => b.classList.toggle("active", b === btn));
    renderSurface(); renderTasks(); renderMatrix();
  }));
  $("#zoom").addEventListener("input", e => {
    state.zoom = +e.target.value;
    $("#zoom-val").textContent = state.zoom + "%";
    renderSurface(); renderTasks();
  });
  const blob = new Blob([JSON.stringify(META, null, 2)], { type: "application/json" });
  $("#download").href = URL.createObjectURL(blob);
  renderProvenance();
  renderChips();
  renderAll();
}
init();
</script>
</body>
</html>
"##;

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
        assert!(html.contains("Dyan"));
        assert!(html.contains("Mock data"));
        assert!(html.contains("demo<\\/script>"));
        assert_eq!(html.matches("</script>").count(), 2);
        assert!(html.contains("data:image/png;base64,"));
    }

    #[test]
    fn dashboard_embeds_live_provider_metadata() {
        let html = render(&[record()], "api", "model-x");
        assert!(html.contains("\"provider\":\"api\""));
        assert!(html.contains("\"model\":\"model-x\""));
        assert!(html.contains("Live API results"));
    }

    #[test]
    fn dashboard_marks_agent_sessions() {
        let html = render(&[record()], "agent", "model-x");
        assert!(html.contains("Agent session data"));
    }
}
