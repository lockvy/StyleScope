# CSS Stats parity tracker

Baseline [cssstats/cssstats at 1bfbf3a](https://github.com/cssstats/cssstats/tree/1bfbf3ae54ff8086cb068eecb5ce958a9509b1c5/packages/cssstats), npm 4.0.5. Checkboxes track capability, not identical JSON or identical results on every input.

- [x] Inspect engine, helpers, fixtures, CLI, API, Gatsby components, docs, license
- [x] Raw UTF-8 and gzip sizes with human units
- [x] Rule count, direct size graph, maximum, mean and selector ranking
- [x] Selector count, values, repeated, type, ID, class, pseudo-class and pseudo-element incidence
- [x] Specificity values, graph in source order, sorted graph, max and mean
- [x] Property and value frequencies, unique pairs and ratio, important, prefixes and spacing resets
- [x] Media totals, unique parameters and nested rule, selector and declaration profiles
- [x] Fonts including shorthand, colors, backgrounds, images, borders, radii, shadows, spacing, layout and z-indices
- [x] Keyframe stops count as rules, excluded from selectors
- [x] CSS text, file, stdin, URL and historical reports
- [x] Compare fixtures against upstream JavaScript
- [x] PostCSS 8 adapter and opt-in external preprocessing for transformed custom properties
- [ ] Hosted API and Wayback integration

## Design notes

The original builds a PostCSS tree, optionally rewrites custom properties, serializes and gzip-compresses it, walks rules repeatedly and reparses media contents. Its optional repeated selector helper sorts and repeatedly concatenates arrays. These are candidate costs from source inspection, not profiling results. The decimal chart caps each component at 9. The font size helper reads the family from shorthand. StyleScope should preserve input, show full tuples and extract the actual size.

[csskit](https://csskit.rs/docs/) has Rust color and compatibility analysis. [Fallow](https://docs.rs/fallow-extract/latest/fallow_extract/css_metrics/index.html) exposes Rust CSS metrics. [Project Wallace](https://github.com/projectwallace/css-analyzer) offers detailed design token and complexity reports. [Lightning CSS](https://lightningcss.dev/) is attractive for transformations. We need source fidelity including duplicate declarations and unknown syntax, so use its underlying cssparser tokenizer without a transformation AST. Measure before considering a faster path.
