import { $, esc, icon, metrics, summary, render } from "./render.js";
import { fetchCss, limit } from "./network.js";
let current,
  tab = "Overview",
  mode = "paste",
  timer,
  worker;
const dialog = $("#input"),
  menu = $("#menu");
const historyKey = "stylescope:history:1";
const theme = document.documentElement.dataset;
function notify(message) {
  clearTimeout(timer);
  $("#toast").textContent = message;
  timer = setTimeout(() => ($("#toast").textContent = ""), 3000);
}
function setTheme(value) {
  theme.theme = value;
  $("#theme").innerHTML = icon(value === "dark" ? "sun" : "moon");
}
document
  .querySelectorAll("[data-icon]")
  .forEach((e) => (e.outerHTML = icon(e.dataset.icon)));
try {
  setTheme(localStorage.getItem("stylescope:theme") || "dark");
} catch {
  setTheme("dark");
}
$("#theme").onclick = () => {
  setTheme(theme.theme === "dark" ? "light" : "dark");
  try {
    localStorage.setItem("stylescope:theme", theme.theme);
  } catch {
    notify("Theme will reset on reload");
  }
};
function select(key) {
  tab = key;
  document.querySelectorAll("[data-tab]").forEach((b) => {
    if (b.dataset.tab === tab) b.setAttribute("aria-current", "true");
    else b.removeAttribute("aria-current");
  });
  if (current) render(current.report, key, notify);
}
$("#overview").onclick = () => select("Overview");
$("#view").onclick = (e) => {
  if (e.target.dataset.go) select(e.target.dataset.go);
};
document
  .querySelectorAll("[data-tab]")
  .forEach((b) => (b.onclick = () => select(b.dataset.tab)));
function show(item) {
  current = item;
  $("#demo").hidden = !item.demo;
  $("#name").textContent = item.name;
  $("#status").textContent = item.report.stats.skipped
    ? item.report.stats.skipped + " fragments skipped. Check the source."
    : "";
  $("#results").hidden = false;
  $("#source pre").textContent = item.css;
  $("#compare").hidden = true;
  summary(item.report);
  select("Overview");
  $("#save").disabled = $("#export").disabled = false;
}
function analyze(css, name, demo = false) {
  if (!css.trim()) throw Error("Enter some CSS first.");
  if (new Blob([css]).size > limit)
    throw Error("Use the CLI for files over 4 MiB.");
  worker?.terminate();
  worker = new Worker("./worker.js", { type: "module" });
  $("#status").textContent = "Analyzing…";
  $("#save").disabled = $("#export").disabled = true;
  worker.onerror = () => {
    $("#status").textContent =
      "Could not run the analyzer. Check the WebAssembly build or try a smaller file.";
    $("#save").disabled = $("#export").disabled = !current;
  };
  worker.onmessage = ({ data }) => {
    if (data.error) {
      worker.onerror();
      return;
    }
    show({ css, name, demo, report: data.report });
  };
  worker.postMessage(css);
}
function popup(title, html) {
  $("#menu h2").textContent = title;
  $("#options").innerHTML = html;
  menu.showModal();
}
function history() {
  try {
    return JSON.parse(localStorage.getItem(historyKey) || "[]");
  } catch {
    return [];
  }
}
$("#save").onclick = () => {
  if (!current) return;
  const { css, name } = current;
  try {
    localStorage.setItem(
      historyKey,
      JSON.stringify(
        [
          { css, name, date: new Date(), metrics: metrics(current.report) },
          ...history(),
        ].slice(0, 10),
      ),
    );
    notify("Saved in this browser");
  } catch {
    notify("Browser storage unavailable or full. Export JSON instead.");
  }
};
$("#history").onclick = () => {
  const items = history();
  popup(
    "History",
    "<p>Last 10 saved stylesheets in this browser. Compare shows current minus saved.</p>" +
      (items
        .map(
          ({ name, date }, i) =>
            `<div class="item"><div>${esc(name)}<br><small>${new Date(date).toLocaleString()}</small></div><button data-open="${i}">Open</button><button data-diff="${i}" ${current ? "" : "disabled"}>Compare</button><button data-remove="${i}">Delete</button></div>`,
        )
        .join("") || "<p>No saved stylesheets yet.</p>"),
  );
  $("#options").onclick = ({ target: b }) => {
    const { open, diff, remove } = b.dataset;
    if (open !== undefined) {
      menu.close();
      analyze(items[open].css, items[open].name);
    }
    if (remove !== undefined) {
      items.splice(Number(remove), 1);
      localStorage.setItem(historyKey, JSON.stringify(items));
      menu.close();
      $("#history").click();
    }
    if (diff !== undefined) {
      const prior = items[diff],
        el = $("#compare");
      el.textContent =
        "vs " +
        prior.name +
        " · " +
        Object.entries(metrics(current.report))
          .map(([key, value]) => {
            const delta = value - prior.metrics[key];
            return key + " " + (delta > 0 ? "+" : "") + delta;
          })
          .join(" · ");
      el.hidden = false;
      menu.close();
    }
  };
};
$("#export").onclick = () => {
  if (!current) return;
  popup(
    "Export report",
    ["JSON", "CSV", "HTML", "Print / PDF"]
      .map((f) => `<button class="btn">${f}</button>`)
      .join(""),
  );
  $("#options").onclick = ({ target }) => {
    if (!target.matches("button")) return;
    const f = target.textContent.toLowerCase();
    menu.close();
    if (f.startsWith("print")) {
      window.print();
      return;
    }
    const rows = Object.entries(metrics(current.report));
    const json = JSON.stringify(current.report, null, 2);
    const content =
      f === "json"
        ? json
        : f === "csv"
          ? "metric,value\n" + rows.map((row) => row.join(",")).join("\n")
          : `<!doctype html><meta charset="utf-8"><title>StyleScope</title><style>body{font:16px system-ui;margin:5%}pre{white-space:pre-wrap;overflow-wrap:anywhere}</style><h1>StyleScope · ${esc(current.name)}</h1><dl>${rows.map(([k, v]) => `<dt>${k}</dt><dd>${v}</dd>`).join("")}</dl><details><summary>Full analysis</summary><pre>${esc(json)}</pre></details>`;
    const a = document.createElement("a");
    a.download = "stylescope." + f;
    a.href = URL.createObjectURL(
      new Blob([content], {
        type: f === "json" ? "application/json" : "text/" + f,
      }),
    );
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 1000);
  };
};
document
  .querySelectorAll("[data-close]")
  .forEach((b) => (b.onclick = () => b.closest("dialog").close()));
$("#new").onclick = () => {
  $("#problem").textContent = "";
  dialog.showModal();
};
document.querySelectorAll("[data-mode]").forEach(
  (b) =>
    (b.onclick = () => {
      mode = b.dataset.mode;
      document.querySelectorAll("[data-mode]").forEach((t) => {
        $("#" + t.dataset.mode).hidden = b !== t;
        if (b === t) t.setAttribute("aria-current", "true");
        else t.removeAttribute("aria-current");
      });
      $("#url input").disabled = mode !== "url";
      $("#problem").textContent = "";
    }),
);
async function upload(file) {
  if (!file || !file.name.toLowerCase().endsWith(".css"))
    throw Error("Choose a .css file.");
  if (file.size > limit) throw Error("Use the CLI for files over 4 MiB.");
  analyze(await file.text(), file.name);
}
$("#entry").onsubmit = async (e) => {
  e.preventDefault();
  const submit = $("#entry button");
  submit.disabled = true;
  try {
    if (mode === "upload") await upload($("#upload input").files[0]);
    if (mode === "paste") analyze($("#paste").value, "Pasted CSS");
    if (mode === "url") {
      const url = $("#url input").value;
      const css = await fetchCss(url);
      if (!dialog.open) return;
      analyze(css, new URL(url).hostname);
    }
    dialog.close();
  } catch (error) {
    $("#problem").textContent = error.message + " Check CORS for remote URLs.";
  } finally {
    submit.disabled = false;
  }
};
window.ondragover = (e) => {
  e.preventDefault();
  document.body.classList.add("drag");
};
window.ondragleave = (e) => {
  if (!e.relatedTarget) document.body.classList.remove("drag");
};
window.ondrop = async (e) => {
  e.preventDefault();
  document.body.classList.remove("drag");
  try {
    await upload(e.dataTransfer.files[0]);
    dialog.close();
    menu.close();
  } catch (error) {
    if (dialog.open) $("#problem").textContent = error.message;
    else notify(error.message);
  }
};
try {
  const response = await fetch("./stylescope.css");
  if (!response.ok) throw Error("Sample missing");
  if (!worker) analyze(await response.text(), "stylescope.css", true);
} catch (error) {
  $("#status").textContent = error.message;
}
