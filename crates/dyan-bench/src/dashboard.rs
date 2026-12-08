use std::time::{SystemTime, UNIX_EPOCH};

use crate::json::escape;
use crate::report::Record;

/// Render a single self-contained HTML file. Data is embedded so the page works
/// from disk (no fetch/CORS problems) and can be published on GitHub Pages.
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
    TEMPLATE.replace("__DYAN_DATA__", &data)
}

const TEMPLATE: &str = r##"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Dyan benchmark</title>
<style>
  :root {
    --bg: #f6f7f9;
    --panel: #ffffff;
    --ink: #17191d;
    --muted: #656b76;
    --line: #dde1e7;
    --en: #2f6fed;
    --zh: #d14545;
    --hy: #7a4bd0;
    --rust: #b46b13;
    --ok: #18794e;
    --bad: #b42318;
  }
  * { box-sizing: border-box; }
  body {
    margin: 0; background: var(--bg); color: var(--ink);
    font: 15px/1.5 ui-sans-serif, system-ui, -apple-system, "Segoe UI", sans-serif;
  }
  main { max-width: 1180px; margin: 0 auto; padding: 32px 20px 60px; }
  h1 { margin: 0 0 4px; font-size: 30px; letter-spacing: -0.02em; }
  h2 { margin: 32px 0 12px; font-size: 18px; }
  .sub { color: var(--muted); margin: 0 0 18px; }
  .banner {
    border: 1px solid var(--line); border-radius: 10px; padding: 12px 14px;
    background: #fff8e6; color: #6b4b00; margin: 18px 0;
  }
  .banner.live { background: #eaf7ef; color: #14532d; }
  .cards { display: grid; grid-template-columns: repeat(auto-fit, minmax(150px, 1fr)); gap: 12px; }
  .card { background: var(--panel); border: 1px solid var(--line); border-radius: 10px; padding: 14px; }
  .card .k { color: var(--muted); font-size: 12px; text-transform: uppercase; letter-spacing: .05em; }
  .card .v { font-size: 24px; font-weight: 650; margin-top: 4px; }
  .controls { display: flex; flex-wrap: wrap; gap: 10px; align-items: center; margin: 14px 0; }
  .chip { display: inline-flex; align-items: center; gap: 6px; background: var(--panel);
          border: 1px solid var(--line); border-radius: 999px; padding: 6px 11px; cursor: pointer; }
  select, button {
    font: inherit; color: var(--ink); background: var(--panel); border: 1px solid var(--line);
    border-radius: 8px; padding: 7px 10px;
  }
  button { cursor: pointer; }
  button.active { background: var(--ink); color: #fff; border-color: var(--ink); }
  .panel { background: var(--panel); border: 1px solid var(--line); border-radius: 12px; padding: 18px; }
  .bars { display: grid; gap: 12px; }
  .bar-row { display: grid; grid-template-columns: 56px 1fr 96px; gap: 12px; align-items: center; }
  .bar-label { font-weight: 600; }
  .bar-track { background: #eef0f4; border-radius: 7px; height: 20px; overflow: hidden; }
  .bar-fill { height: 100%; min-width: 2px; border-radius: 7px; transition: width .2s ease; }
  .bar-fill.en { background: var(--en); } .bar-fill.zh { background: var(--zh); }
  .bar-fill.hy { background: var(--hy); } .bar-fill.rust { background: var(--rust); }
  .bar-value { text-align: right; font-variant-numeric: tabular-nums; color: var(--muted); }
  table { width: 100%; border-collapse: collapse; font-size: 14px; }
  th, td { text-align: left; padding: 9px 8px; border-bottom: 1px solid var(--line); }
  th { color: var(--muted); font-weight: 600; font-size: 12px; text-transform: uppercase; letter-spacing: .04em; }
  td.num, th.num { text-align: right; font-variant-numeric: tabular-nums; }
  .ok { color: var(--ok); font-weight: 600; }
  .bad { color: var(--bad); font-weight: 600; }
  .failures { margin: 0; padding-left: 20px; }
  .failures li { margin: 8px 0; color: var(--muted); }
  .failures code { color: var(--ink); }
  .foot { color: var(--muted); font-size: 13px; margin-top: 30px; }
  .empty { color: var(--muted); padding: 16px 0; }
  a { color: var(--en); }
</style>
</head>
<body>
<main>
  <h1>Dyan benchmark</h1>
  <p class="sub"><span id="meta-model"></span> · generated <span id="meta-date"></span></p>
  <div id="provenance" class="banner"></div>

  <div class="cards" id="cards"></div>

  <h2>Variant comparison</h2>
  <div class="controls">
    <label>Task <select id="task-select"><option value="all">All tasks</option></select></label>
    <span id="variant-chips"></span>
  </div>
  <div class="controls" id="metric-buttons"></div>
  <div class="panel">
    <div class="bars" id="bars"></div>
    <div class="empty" id="bars-empty" hidden>No runs match these filters.</div>
  </div>

  <h2>Per-task results</h2>
  <div class="panel">
    <table>
      <thead><tr><th>Task</th><th>Variant</th><th class="num">Runs</th><th class="num">Pass</th><th class="num">Pass@1</th><th class="num">Attempts</th><th class="num">Tokens/run</th><th class="num">Time/run</th></tr></thead>
      <tbody id="task-rows"></tbody>
    </table>
    <div class="empty" id="table-empty" hidden>No runs match these filters.</div>
  </div>

  <h2>Failures</h2>
  <div class="panel">
    <ul class="failures" id="failures"></ul>
    <div class="empty" id="failures-empty" hidden>No failures in the current selection.</div>
  </div>

  <p class="foot">
    <a id="download" download="dyan-benchmark.json">Download embedded data (JSON)</a>.
    Raw source, generated Rust and stdout stay in the work directory for inspection.
  </p>
</main>

<script id="dyan-data" type="application/json">__DYAN_DATA__</script>
<script>
const META = JSON.parse(document.getElementById("dyan-data").textContent);
const DATA = META.records;
const ALL_VARIANTS = [...new Set(DATA.map(r => r.variant))];
const ALL_TASKS = [...new Set(DATA.map(r => r.task))].sort();
const state = { task: "all", metric: "pass", active: new Set(ALL_VARIANTS) };

const esc = s => String(s).replace(/[&<>"']/g, c => ({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
const pct = n => n === null || n === undefined ? "n/a" : (n * 100).toFixed(0) + "%";
const int = n => n === null || n === undefined ? "n/a" : Math.round(n).toLocaleString();
const money = n => n === null || n === undefined ? "n/a" : "$" + n.toFixed(n < 0.01 ? 6 : 4);
const ms = n => n === null || n === undefined ? "n/a" : Math.round(n).toLocaleString() + "ms";

function stats(rs) {
  const runs = rs.length;
  const successes = rs.filter(r => r.success).length;
  const first = rs.filter(r => r.success && r.attempts === 1).length;
  const duration = rs.reduce((a, r) => a + (r.elapsed_ms || 0), 0);
  const gen = rs.reduce((a, r) => a + (r.generation_ms || 0), 0);
  const attempts = rs.reduce((a, r) => a + (r.attempts || 0), 0);
  const tokens = rs.reduce((a, r) => a + (r.input_tokens || 0) + (r.output_tokens || 0), 0);
  const costs = rs.filter(r => r.cost_usd !== null && r.cost_usd !== undefined);
  const costKnown = costs.length > 0;
  const cost = costs.reduce((a, r) => a + r.cost_usd, 0);
  return {
    runs, successes, first, attempts, tokens, duration, gen,
    passRate: runs ? successes / runs : null,
    pass1: runs ? first / runs : null,
    attemptsPerRun: runs ? attempts / runs : null,
    tokensPerRun: runs ? tokens / runs : null,
    timePerRun: runs ? duration / runs : null,
    genPerRun: runs ? gen / runs : null,
    costPerSuccess: costKnown && successes ? cost / successes : null,
    costKnown
  };
}

function filtered() {
  return DATA.filter(r =>
    (state.task === "all" || r.task === state.task) && state.active.has(r.variant)
  );
}

function variantStats(rs) {
  return ALL_VARIANTS.filter(v => state.active.has(v)).map(v => {
    const s = stats(rs.filter(r => r.variant === v));
    return { variant: v, ...s };
  });
}

const METRICS = [
  ["pass", "Pass rate"], ["pass1", "Pass@1"], ["tokens", "Tokens/run"],
  ["cost", "Cost/success"], ["time", "Time/run"], ["attempts", "Attempts/run"]
];

function metricValue(s, metric) {
  if (metric === "pass") return s.passRate === null ? null : s.passRate * 100;
  if (metric === "pass1") return s.pass1 === null ? null : s.pass1 * 100;
  if (metric === "tokens") return s.tokensPerRun;
  if (metric === "cost") return s.costPerSuccess;
  if (metric === "time") return s.timePerRun;
  return s.attemptsPerRun;
}

function metricText(value, metric) {
  if (value === null || value === undefined) return "n/a";
  if (metric === "pass" || metric === "pass1") return value.toFixed(0) + "%";
  if (metric === "cost") return money(value);
  if (metric === "time") return ms(value);
  if (metric === "attempts") return value.toFixed(2);
  return int(value);
}

function renderSummary(rs) {
  const s = stats(rs);
  const cards = [
    ["Runs", int(s.runs)],
    ["Pass rate", pct(s.passRate)],
    ["Pass@1", pct(s.pass1)],
    ["Attempts/run", s.attemptsPerRun === null ? "n/a" : s.attemptsPerRun.toFixed(2)],
    ["Tokens/run", int(s.tokensPerRun)],
    ["Time/run", ms(s.timePerRun)],
    ["Cost/success", s.costKnown ? money(s.costPerSuccess) : "n/a"]
  ];
  document.getElementById("cards").innerHTML = cards.map(([k, v]) =>
    `<div class="card"><div class="k">${esc(k)}</div><div class="v">${esc(v)}</div></div>`
  ).join("");
}

function renderBars(rs) {
  const rows = variantStats(rs);
  const values = rows.map(s => ({ s, value: metricValue(s, state.metric) }));
  const numeric = values.map(v => v.value ?? 0);
  const max = Math.max(1, ...numeric);
  document.getElementById("bars").innerHTML = values.map(({s, value}) => {
    const width = value === null ? 0 : (state.metric === "pass" || state.metric === "pass1")
      ? Math.min(100, value) : Math.min(100, value / max * 100);
    return `<div class="bar-row">
      <div class="bar-label">${esc(s.variant)}</div>
      <div class="bar-track"><div class="bar-fill ${esc(s.variant)}" style="width:${width}%"></div></div>
      <div class="bar-value">${esc(metricText(value, state.metric))}</div>
    </div>`;
  }).join("");
  document.getElementById("bars-empty").hidden = rows.length > 0;
}

function renderTable(rs) {
  const tasks = [...new Set(rs.map(r => r.task))].sort();
  const variants = ALL_VARIANTS.filter(v => state.active.has(v));
  const rows = [];
  for (const task of tasks) {
    for (const variant of variants) {
      const s = stats(rs.filter(r => r.task === task && r.variant === variant));
      if (!s.runs) continue;
      rows.push(`<tr>
        <td>${esc(task)}</td><td>${esc(variant)}</td><td class="num">${s.runs}</td>
        <td class="num ${s.successes === s.runs ? "ok" : (s.successes ? "" : "bad")}">${pct(s.passRate)}</td>
        <td class="num">${pct(s.pass1)}</td><td class="num">${s.attemptsPerRun.toFixed(2)}</td>
        <td class="num">${int(s.tokensPerRun)}</td><td class="num">${ms(s.timePerRun)}</td>
      </tr>`);
    }
  }
  document.getElementById("task-rows").innerHTML = rows.join("");
  document.getElementById("table-empty").hidden = rows.length > 0;
}

function renderFailures(rs) {
  const failures = rs.filter(r => !r.success);
  document.getElementById("failures").innerHTML = failures.map(r => {
    const reason = (r.error || "unknown failure").split("\n")[0];
    return `<li><code>${esc(r.task)}</code> / ${esc(r.variant)} / run ${r.run}: ${esc(reason)}</li>`;
  }).join("");
  document.getElementById("failures-empty").hidden = failures.length > 0;
}

function render() {
  const rs = filtered();
  renderSummary(rs);
  renderBars(rs);
  renderTable(rs);
  renderFailures(rs);
}

function init() {
  document.getElementById("meta-model").textContent = `${META.provider} · ${META.model}`;
  document.getElementById("meta-date").textContent = new Date(META.generated * 1000).toLocaleString();

  const banner = document.getElementById("provenance");
  if (META.provider === "mock") {
    banner.textContent = "Mock data: these runs use checked-in fixtures. This page validates the pipeline and is not a model benchmark.";
  } else if (META.provider === "agent") {
    banner.className = "banner live";
    banner.textContent = "Agent session data from OpenCode, read from the local session database: real DeepSeek tokens; input includes cache reads and output includes reasoning. Time is session duration, not only generation; cost is estimated at list prices, not billed usage. Dyan zh runs in the final benchmark may use task skeletons; see RESULTS.md section 11.";
  } else {
    banner.className = "banner live";
    banner.textContent = `Live API results from ${META.model}. Cost is estimated from the configured token prices.`;
  }

  document.getElementById("task-select").innerHTML =
    `<option value="all">All tasks</option>` + ALL_TASKS.map(t => `<option value="${esc(t)}">${esc(t)}</option>`).join("");
  document.getElementById("task-select").addEventListener("change", e => { state.task = e.target.value; render(); });

  document.getElementById("variant-chips").innerHTML = ALL_VARIANTS.map(v =>
    `<label class="chip"><input type="checkbox" data-variant="${esc(v)}" checked> ${esc(v)}</label>`
  ).join("");
  document.querySelectorAll("[data-variant]").forEach(cb => cb.addEventListener("change", () => {
    if (cb.checked) state.active.add(cb.dataset.variant); else state.active.delete(cb.dataset.variant);
    render();
  }));

  document.getElementById("metric-buttons").innerHTML = METRICS.map(([id, label]) =>
    `<button data-metric="${id}" class="${id === state.metric ? "active" : ""}">${label}</button>`
  ).join("");
  document.querySelectorAll("[data-metric]").forEach(btn => btn.addEventListener("click", () => {
    state.metric = btn.dataset.metric;
    document.querySelectorAll("[data-metric]").forEach(b => b.classList.toggle("active", b === btn));
    renderBars(filtered());
  }));

  const blob = new Blob([JSON.stringify(META, null, 2)], { type: "application/json" });
  document.getElementById("download").href = URL.createObjectURL(blob);
  render();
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
    fn dashboard_is_self_contained_and_escapes_script_closers() {
        let html = render(&[record()], "mock", "fixture");
        assert!(html.contains("Dyan benchmark"));
        assert!(html.contains("Mock data"));
        assert!(html.contains("demo<\\/script>"));
        assert_eq!(html.matches("</script>").count(), 2);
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
