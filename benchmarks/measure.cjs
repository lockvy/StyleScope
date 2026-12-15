const stats = require('cssstats');
const fs = require('node:fs');
if (process.argv[2]) {
  const css = fs.readFileSync(process.argv[2], 'utf8');
  const start = performance.now();
  const result = stats(css, {preserveCustomProperties: true, specificityGraph: true});
  const elapsed = performance.now() - start;
  const { rules, selectors, declarations, mediaQueries, gzipSize } = result;
  console.log(JSON.stringify([elapsed, rules.total, selectors.total, declarations.total,
    Object.keys(declarations.properties).length, declarations.unique, mediaQueries.total,
    selectors.specificity.max, gzipSize]));
}
