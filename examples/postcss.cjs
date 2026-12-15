// PostCSS 8 adapter for an installed or explicitly located StyleScope binary.
const { execFileSync } = require('node:child_process');
module.exports = ({binary = 'stylescope'} = {}) => ({
  postcssPlugin: 'stylescope',
  OnceExit(root, {result}) {
    const data = execFileSync(binary, ['-', '--format', 'json'], {
      input: root.toString(),
      encoding: 'utf8',
      maxBuffer: 64 * 1024 * 1024,
      windowsHide: true
    });
    result.messages.push({type: 'stylescope', plugin: 'stylescope', stats: JSON.parse(data)});
  }
});
module.exports.postcss = true;
