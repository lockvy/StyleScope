export const $ = (selector) => document.querySelector(selector);
export const esc = (value) =>
  String(value)
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;");
const count = (object) => Object.keys(object).length;
const sorted = (object) => Object.entries(object).sort((a, b) => b[1] - a[1]);
const sum = (object) => Object.values(object).reduce((a, b) => a + b, 0);
const n = (value) =>
  value.toLocaleString("en-US", { maximumFractionDigits: 1 });
const paths = {
  plus: "M12 4v16M4 12h16",
  arrow: "M6 18 18 6M6 6h12v12",
  file: "M5 2h9l5 5v15H5z M14 2v6h5 M8 12h8m-8 4h6",
  bookmark: "M6 3h12v18l-6-4-6 4z",
  download: "M12 3v12m-5-5 5 5 5-5M4 15v5h16v-5",
  moon: "M20 14A9 9 0 0 1 10 3a9 9 0 1 0 10 11Z",
  sun: "M17 12a5 5 0 1 1-10 0 5 5 0 1 1 10 0M12 2v2m0 16v2M2 12h2m16 0h2M5 5l1 1m12 12 1 1m0-14-1 1M6 18l-1 1",
  lock: "M5 10h14v11H5zM8 10V7a4 4 0 0 1 8 0v3",
  github:
    "M9 21v-3c-4 1-4-2-6-2m12 5v-4a4 4 0 0 0-1-2c4-.5 7-2 7-7a6 6 0 0 0-2-4l-.2-3-4 1.5a11 11 0 0 0-6 0L5 1l-.2 3A6 6 0 0 0 3 8c0 5 3 6.5 7 7a4 4 0 0 0-1 2",
  rules: "m2 7 10-5 10 5-10 5z M2 12l10 5 10-5M2 17l10 5 10-5",
  selectors: "m4 3 17 8-8 2-2 8z M14 14l6 6",
  declarations: "M9 3H7v6l-3 3 3 3v6h2m6-18h2v6l3 3-3 3v6h-2",
  score: "M4 18a10 10 0 1 1 16 0M12 14l5-6M10 14a2 2 0 1 0 4 0 2 2 0 0 0-4 0",
};
export function icon(key) {
  return `<i><svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="${paths[key]}"/></svg></i>`;
}
export function metrics(r) {
  const s = r.stats,
    q = r.summary;
  return {
    rules: s.rules.length,
    selectors: s.selectors.length,
    declarations: s.declarations,
    bytes: r.bytes,
    gzip: r.gzip,
    score: q.score,
    colors: count(s.colors),
    properties: count(s.properties),
    media: r.media.length,
  };
}
export function summary(r) {
  const m = metrics(r),
    q = r.summary;
  const data = [
    ["rules", "Rules", n(m.rules), "", n(q.average_rule) + " decl. / rule"],
    [
      "selectors",
      "Selectors",
      n(m.selectors),
      "",
      n(count(q.repeated)) + " repeated",
    ],
    [
      "declarations",
      "Declarations",
      n(m.declarations),
      "",
      n(q.unique_pairs) + " unique",
    ],
    [
      "file",
      "File size",
      n(m.bytes / 1024),
      "KiB",
      n(m.gzip / 1024) + " KiB gzip",
    ],
    [
      "score",
      "Maintainability",
      m.score,
      "/ 100",
      m.score >= 90 ? "Excellent" : m.score >= 75 ? "Good" : "Review advised",
    ],
  ];
  $("#metrics").innerHTML = data
    .map(
      ([i, label, value, unit, note]) =>
        `<div class="metric"><div class="row">${icon(i)}${label}</div><b>${value}<span>${unit}</span></b><small>${note}</small></div>`,
    )
    .join("");
  $("#issues").textContent = q.advice.length;
}
function panel(title, subtitle, content, action = "") {
  return `<section class="panel"><div class="row between"><h2>${title}</h2>${action}</div><p class="sub">${subtitle}</p>${content}</section>`;
}
function list(entries) {
  return `<div class="rows">${
    entries
      .slice(0, 150)
      .map(
        ([k, v]) =>
          `<div class="item"><code>${esc(k)}</code><strong>${esc(v)}</strong></div>`,
      )
      .join("") || "<p>No occurrences.</p>"
  }${entries.length > 150 ? "<small>First 150 entries · export JSON for the full list.</small>" : ""}</div>`;
}
function chart(r, kind = "Specificity") {
  const rules = kind === "Rule size",
    q = r.summary;
  const series = rules
    ? r.stats.rules.map((a) => a.declarations)
    : q.specificity_graph;
  const max = rules ? q.max_rule : q.specificity_max;
  const ceil = Math.max(4, Math.ceil(max / 4) * 4);
  const text = `Average ${n(rules ? q.average_rule : q.specificity_average)} &nbsp; · &nbsp; Maximum ${n(max)}`;
  const graph = $("#chart");
  graph.innerHTML = panel(
    rules ? "Declarations per rule" : "Selector specificity",
    text,
    '<div class="graph"></div>',
    `<select aria-label="Chart metric"><option>Specificity</option><option>Rule size</option></select>`,
  );
  const select = graph.querySelector("select");
  select.value = kind;
  select.onchange = () => {
    chart(r, select.value);
    $("#chart select").focus();
  };
  const area = graph.querySelector(".graph");
  if (!series.length) {
    area.textContent = "No data for this metric.";
    return;
  }
  const axis = Array.from(
    { length: 5 },
    (_, i) =>
      `<div class="axis" style="bottom:${i * 25}%"><span>${(ceil * i) / 4}</span></div>`,
  ).join("");
  const ticks = Math.min(series.length, 6);
  const labels = Array.from(
    { length: ticks },
    (_, i) =>
      `<span class="tick" style="left:${(100 * i) / Math.max(1, ticks - 1)}%">${n(1 + Math.round(((series.length - 1) * i) / Math.max(1, ticks - 1)))}</span>`,
  ).join("");
  const bars = [],
    step = Math.ceil(series.length / 175);
  for (let i = 0; i < series.length; i += step) {
    let peak = i;
    for (let j = i + 1; j < Math.min(i + step, series.length); j++)
      if (series[j] > series[peak]) peak = j;
    const label = rules
      ? r.stats.rules[peak].selector
      : r.stats.selectors[peak].text;
    const title = `${step > 1 ? "Peak · " : ""}#${peak + 1}  ${esc(label)}  ·  ${series[peak]}`;
    bars.push(
      `<button aria-label="${title}" tabindex="${i === 0 ? 0 : -1}"><span style="height:${Math.max(1, (100 * series[peak]) / ceil)}%"></span></button>`,
    );
  }
  area.innerHTML =
    axis +
    labels +
    `<div class="bars" role="group" aria-label="Source order, use arrow keys">${bars.join("")}</div><div hidden class="tip"></div>`;
  const tip = area.querySelector(".tip");
  area.querySelectorAll("button").forEach((b) => {
    b.onmouseenter = b.onfocus = () => {
      tip.hidden = false;
      tip.textContent = b.ariaLabel;
    };
    b.onmouseleave = b.onblur = () => (tip.hidden = true);
    b.onkeydown = (e) => {
      const next =
        e.key === "ArrowRight"
          ? b.nextElementSibling
          : e.key === "ArrowLeft"
            ? b.previousElementSibling
            : null;
      if (next) {
        e.preventDefault();
        b.tabIndex = -1;
        next.tabIndex = 0;
        next.focus();
      }
    };
  });
}
function distribution(s) {
  const groups = { Layout: 0, Spacing: 0, Typography: 0, Color: 0, Other: 0 };
  for (const [key, values] of Object.entries(s.properties)) {
    const group = /^(margin|padding|gap|row-gap|column-gap)/.test(key)
      ? "Spacing"
      : /^(font|line-height|letter|text|white-space)/.test(key)
        ? "Typography"
        : /color|background|fill|stroke/.test(key)
          ? "Color"
          : /display|flex|grid|align|justify|width|height|position|overflow|inset|top|bottom|left|right/.test(
                key,
              )
            ? "Layout"
            : "Other";
    groups[group] += sum(values);
  }
  const palette = ["mint", "blue", "violet", "gold", "muted"];
  let pos = 0;
  const arcs = [];
  const rows = Object.entries(groups).map(([name, value], i) => {
    const share = (100 * value) / Math.max(1, s.declarations),
      color = `var(--${palette[i]})`;
    arcs.push(`${color} ${pos}% ${(pos += share)}%`);
    return `<li style="--dot:${color}" title="${value} declarations">${name}<span>${n(share)}%</span></li>`;
  });
  return panel(
    "Property distribution",
    "By declaration count",
    `<div class="legend"><div class="ring" style="background:${s.declarations ? "conic-gradient(" + arcs.join(",") + ")" : "var(--line)"}"><div><b>${n(count(s.properties))}</b><small>Properties</small></div></div><ul>${rows.join("")}</ul></div>`,
  );
}
function palette(s, limit) {
  const entries = sorted(s.colors);
  // Surface contrasting swatches first on the compact overview.
  if (limit === 6) {
    const chroma = ([color]) => {
      if (!/^#[0-9a-f]{6}$/i.test(color)) return 0;
      const channels = color
        .slice(1)
        .match(/../g)
        .map((x) => parseInt(x, 16));
      return Math.max(...channels) - Math.min(...channels);
    };
    entries.sort((a, b) => chroma(b) - chroma(a));
  }
  return panel(
    "Color palette",
    `${entries.length} unique colors · select to copy`,
    `<div class="palette">${entries
      .slice(0, limit)
      .map(
        ([key, c]) =>
          `<button class="swatch" title="${esc(key)} · ${c} uses"><span></span>${esc(key)}</button>`,
      )
      .join("")}</div>`,
    limit === 6
      ? '<button class="link" data-go="Tokens">View all →</button>'
      : "",
  );
}
function properties(s, limit = Infinity) {
  const entries = Object.entries(s.properties)
    .map(([key, v]) => [key, sum(v)])
    .sort((a, b) => b[1] - a[1]);
  const rows = entries
    .slice(0, limit)
    .map(
      ([key, value]) =>
        `<details><summary class="item"><div><code>${esc(key)}</code><em style="width:${(value * 100) / entries[0][1]}%"></em></div><strong>${n(value)}</strong></summary>${list(sorted(s.properties[key]))}</details>`,
    );
  return panel(
    "Property frequency",
    "Expand a property to see its values",
    `<div class="rows">${rows.join("")}</div>`,
    limit === 5
      ? '<button class="link" data-go="Properties">View all →</button>'
      : "",
  );
}
export function render(r, tab, notify) {
  const s = r.stats,
    q = r.summary;
  const grid = (a, b) => `<div class="grid equal">${a}${b}</div>`;
  const table = (name, map) =>
    panel(name, `${count(map)} distinct entries`, list(sorted(map)));
  const view = $("#view");
  if (tab === "Overview") {
    view.innerHTML =
      `<div class="grid"><div id="chart" class="panel"></div>${distribution(s)}</div>` +
      grid(palette(s, 6), properties(s, 5));
    chart(r);
  } else if (tab === "Selectors") {
    const ranking = [...s.selectors].sort(
      (a, b) =>
        b.specificity[0] - a.specificity[0] ||
        b.specificity[1] - a.specificity[1] ||
        b.specificity[2] - a.specificity[2],
    );
    view.innerHTML =
      grid(
        panel(
          "Highest specificity",
          "IDs · classes · elements",
          list(ranking.map((a) => [a.text, a.specificity.join(" · ")])),
        ),
        panel(
          "Largest rules",
          "Direct declarations",
          list(
            [...s.rules]
              .sort((a, b) => b.declarations - a.declarations)
              .map((a) => [a.selector, a.declarations]),
          ),
        ),
      ) +
      grid(
        table("Selector types", q.selector_types),
        table("Repeated selectors", q.repeated),
      );
  } else if (tab === "Properties") {
    view.innerHTML = grid(
      properties(s),
      `<div>${table("At-rules", s.at_rules)}${panel("Media queries", "Rules / selectors / declarations", list(r.media.map((m) => [m.query, [m.stats.rules.length, m.stats.selectors.length, m.stats.declarations].join(" / ")])))}${Object.entries(
        s.conditions,
      )
        .map(([k, v]) => table("@" + esc(k), v))
        .join("")}</div>`,
    );
  } else if (tab === "Tokens") {
    view.innerHTML =
      palette(s, 500) +
      grid(
        table("Font families", s.font_families),
        table("Font sizes", s.font_sizes),
      ) +
      table(
        "Custom properties",
        Object.fromEntries(
          Object.entries(s.properties)
            .filter(([k]) => k.startsWith("--"))
            .map(([k, v]) => [k, Object.keys(v).join(", ")]),
        ),
      );
  } else {
    view.innerHTML =
      panel(
        `Maintainability · ${q.score}/100`,
        "Weighted by duplicate rules, repeated declarations, !important and selector complexity.",
        q.advice.map((a) => `<div class="item">${esc(a)}</div>`).join("") ||
          "<p>No issues flagged by these checks.</p>",
      ) +
      grid(
        table("Duplicate rules", q.duplicates),
        table("Redundant declarations", s.redundant),
      ) +
      grid(
        table("Important declarations", s.important),
        table("Spacing resets", s.resets),
      ) +
      table("Vendor prefixes", s.vendor);
  }
  view.querySelectorAll(".swatch").forEach((b) => {
    b.firstChild.style.backgroundColor = b.textContent;
    b.onclick = async () => {
      try {
        await navigator.clipboard.writeText(b.textContent);
        notify("Copied " + b.textContent);
      } catch {
        notify("Copy unavailable");
      }
    };
  });
}
