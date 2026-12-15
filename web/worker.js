import init, { inspect } from "./pkg/stylescope.js";
const ready = init();
self.onmessage = async ({ data }) => {
  try {
    await ready;
    self.postMessage({ report: JSON.parse(inspect(data)) });
  } catch (error) {
    self.postMessage({ error: String(error) });
  }
};
