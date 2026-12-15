// Only user-initiated, credential-free, CORS-readable public HTTPS resources.
export const limit = 4 * 1024 * 1024;
export function publicUrl(raw, base) {
  const url = new URL(raw, base);
  const host = url.hostname.replace(/\.$/, "");
  if (
    url.protocol !== "https:" ||
    url.port ||
    url.username ||
    url.password ||
    !host.includes(".") ||
    !/[a-z]$/i.test(host) ||
    /(^|\.)(localhost|local|internal|home|lan|test|invalid|arpa)$/i.test(host)
  ) {
    throw Error(
      "Enter a public HTTPS domain without credentials or a custom port.",
    );
  }
  return url;
}
export async function fetchCss(raw) {
  const url = publicUrl(raw);
  const signal = AbortSignal.timeout(12000);
  let remaining = limit;
  async function request(target, allowHTML = false) {
    const response = await fetch(target, {
      signal,
      mode: "cors",
      credentials: "omit",
      redirect: "error",
      referrerPolicy: "no-referrer",
    });
    if (!response.ok) throw Error("HTTP " + response.status);
    const mime = response.headers.get("Content-Type")?.split(";")[0].trim();
    if (mime !== "text/css" && !(allowHTML && mime === "text/html"))
      throw Error("Expected CSS or HTML.");
    const reader = response.body.getReader(),
      decoder = new TextDecoder();
    let result = "";
    while (true) {
      const { done, value } = await reader.read();
      if (done) break;
      remaining -= value.length;
      if (remaining < 0) {
        await reader.cancel();
        throw Error("URL response exceeds 4 MiB.");
      }
      result += decoder.decode(value, { stream: true });
    }
    return [mime, result + decoder.decode()];
  }
  const [type, text] = await request(url, true);
  if (type === "text/css") return text;
  const template = document.createElement("template");
  template.innerHTML = text; // Inert. Never attached to the live document.
  const styles = [];
  let links = 0;
  for (const node of template.content.querySelectorAll(
    'style,link[rel~="stylesheet" i][href]',
  )) {
    let css = node.textContent;
    if (node.localName === "link") {
      if (++links > 10)
        throw Error("More than 10 stylesheet links. Upload a bundle instead.");
      css = (await request(publicUrl(node.getAttribute("href"), url)))[1];
    }
    styles.push(node.media ? "@media " + node.media + "{" + css + "}" : css);
  }
  if (!styles.length) throw Error("No static stylesheets found.");
  return styles.join("\n");
}
