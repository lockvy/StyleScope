const fs = require('node:fs');
const {execFileSync} = require('node:child_process');
const assert = require('node:assert/strict');
const stats = require('cssstats');
const exe = process.argv[2] || './target/release/stylescope';
for (const file of ['tests/fixtures/upstream.css','benchmarks/node_modules/bootstrap/dist/css/bootstrap.min.css','benchmarks/node_modules/purecss/build/pure-min.css']) {
  const css = fs.readFileSync(file,'utf8');
  const js = stats(css,{preserveCustomProperties:true,specificityGraph:true});
  const rust = JSON.parse(execFileSync(exe,[file,'-f','json'],{maxBuffer:32e6}));
  assert.deepEqual([rust.metrics.rules,rust.metrics.selectors,rust.metrics.declarations,rust.metrics.properties,
    rust.summary.unique_pairs,rust.metrics.media,rust.metrics.specificity],
    [js.rules.total,js.selectors.total,js.declarations.total,Object.keys(js.declarations.properties).length,
    js.declarations.unique,js.mediaQueries.total,js.selectors.specificity.max]);
  if(file.includes('upstream')){
    assert.deepEqual(rust.summary.specificity_graph,js.selectors.specificity.graph);
    assert.deepEqual(rust.stats.rules.map(r=>r.declarations),js.rules.size.graph);
    assert.deepEqual(rust.stats.selectors.map(s=>s.text),js.selectors.values);
  }
  console.log('PASS',file);
}

const postcss = require('postcss');
const customProperties = require('postcss-custom-properties');
const adapter = require('../examples/postcss.cjs');
const source = ':root { --ink: teal } a { color: var(--ink) }';
for (const transform of [false,true]) {
  const plugins = transform ? [customProperties({preserve:false})] : [];
  const result = postcss([...plugins,adapter({binary:exe})]).process(source,{from:undefined}).sync();
  const report = result.messages.find(m=>m.type==='stylescope').stats;
  assert.equal(report.stats.properties.color[transform?'teal':'var(--ink)'],1);
}
console.log('PASS PostCSS authored and transformed values');
