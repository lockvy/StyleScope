# Inside StyleScope

## System

```mermaid
flowchart LR
  Files[Files and stdin] --> CLI[Clap CLI]
  CLI --> Rust[Rust library]
  Browser[Browser UI] --> Worker[Module worker]
  Worker --> WASM[wasm-bindgen]
  WASM --> Rust
  Rust --> Report
  Report --> CLI
  Report --> Worker
  CLI --> Archive[Reports and budgets]
  Worker --> Browser
```

There is no application backend. The browser imports a static Wasm module and fetches URLs directly. Native filesystem, command parser and thread pool dependencies are excluded from the browser build. `cargo rustc --crate-type cdylib` builds only the Wasm dynamic library. This avoids producing a Windows DLL that conflicts with the CLI's debug symbols.

## Parsing pipeline

```mermaid
flowchart TD
  Source[UTF-8 input] --> Tokens[cssparser component tokens]
  Tokens --> Rule[Rule or at-rule block]
  Rule --> Selector[Selector list and parent tuple]
  Rule --> Value[Declaration boundaries]
  Value --> Freq[Property and value counts]
  Value --> Design[Fonts, colors, resets]
  Rule --> Media[Condition profiles]
  Selector --> Summary
  Freq --> Summary
  Design --> Summary
  Media --> Summary
  Source --> Compression[Gzip byte count]
  Summary --> Report
  Compression --> Report
```

The scanner borrows slices until a metric must outlive parsing. It retains ordered rule and selector records, per-property frequency maps and separate media profiles. It avoids a full transformation tree. Tokenization is tolerant, so malformed input may yield partial observations. `skipped` is a count of discarded fragments, not a validity guarantee. Nesting is bounded at 24 block levels including truncation, selector-function recursion at 24 and color-function inspection at 20.

Selector weights are lexicographic triples of IDs, class-like components and type-like components. `:where()` contributes zero. The strongest branch of `:is()`, `:not()` and `:has()` contributes its weight. `:nth-child(... of S)` adds the strongest selector in S to its pseudo-class. Nesting adds the strongest parent weight implicitly or at each explicit ampersand. Graph values use 100a + 10b + c with each component capped at 9. Rank with tuples when resolving ties. Complexity counts compounds, including additional steps in the most complex functional branch. Selector type incidence is per selector, including nested arguments.

## Data and comparisons

```mermaid
classDiagram
  Report *-- Stats
  Report *-- Summary
  Report *-- Media
  Media *-- Stats
  Stats *-- Rule
  Stats *-- Selector
  class Report {
    bytes
    gzip
    combine()
  }
  class Stats {
    properties
    conditions
    summarize()
    rankings()
  }
  class Summary {
    score
    duplicates
    specificity_graph
    advice
  }
```

Property names and values are retained as trimmed source spellings. A unique pair joins a property with a value, ignoring importance. An exact repeated declaration within one block also requires equal importance. A duplicate rule repeats a 128-bit prefix of a BLAKE3 fingerprint of the enclosing headers, trimmed selector and source block. Whitespace inside the block matters. Identical selectors in different enclosing conditions are deliberately distinct for this check. Review order, fallbacks and specificity before removing anything.

## Maintainability

Subtract the following weighted rates from 100, rounding the total deduction to the nearest integer. An empty denominator contributes zero.

| Weight | Numerator | Denominator |
|---:|---|---|
| 30 | Extra copies of duplicate rules | Rules |
| 25 | Extra identical declarations in one block | Declarations |
| 20 | Important declarations | Declarations |
| 25 | Selectors with an ID, over four class-like units or over four compounds | Selectors |

For `a{color:red;color:red}` one of two declarations is redundant. The deduction is 12.5 rounded to 13, giving **87**. The model is an explicit heuristic, not a predictor trained on projects. No automatic rewrites occur.

## Parallel analysis

```mermaid
flowchart LR
  Walk[Sorted CSS paths] --> Pool[Rayon workers]
  Pool --> Hash[BLAKE3 content key]
  Hash -->|hit| Cache[Versioned JSON cache]
  Hash -->|miss| Scan[Analyze file]
  Scan --> Cache
  Scan --> Merge[Ordered merge]
  Cache --> Merge
  Merge --> Score[Recompute project summary]
```

A single native input of at least 512 KiB outside Rayon overlaps compression with parsing if parallelism is available. Directory analysis schedules whole files, avoiding nested gzip threads. It sums individual transfer sizes and recomputes project-wide uniqueness, duplicates and score. Output order follows sorted paths. Line numbers are file-local, and aggregate records currently lack filenames. Cache keys include the package version. Clear the cache if changing engine semantics locally without changing version. Cache hits still read and hash input.

Memory grows with ordered metrics, distinct values and repeated media profiles. Deep media queries can multiply storage. Parallel files, JSON decoding and browser message copies also raise peaks. The benchmarks time an in-memory report without full serialization.

## Browser and report generation

```mermaid
sequenceDiagram
  participant UI as Dashboard
  participant URL as Optional public HTTPS origin
  participant W as Web Worker
  participant R as Rust Wasm
  opt URL import
    UI->>URL: CORS fetch without credentials
    URL-->>UI: Static HTML or CSS
  end
  UI->>W: Source string
  W->>R: inspect
  R-->>W: JSON report
  W-->>UI: Structured clone
  UI->>UI: Charts, saved history or download
```

```mermaid
flowchart LR
  Report --> Metrics[Scalar metrics]
  Prior[Optional baseline] --> Delta
  Metrics --> Delta
  Metrics --> Limits[Budget evaluation]
  Delta --> Export
  Limits --> Export
  Report --> Export
  Export --> Full[JSON or HTML]
  Export --> Compact[Text, PDF or CSV]
  Limits --> Status[CLI exit code]
```

CSV contains numeric metrics only. Native PDF is a one-page summary. Native HTML includes escaped full JSON. The browser provides JSON, CSV, HTML and a print layout. For stable automation compare the same release, budget file and set of inputs.
