# Memory search benchmarks

**English** · [한국어](./memory-benchmarks.ko.md)

`pdks-memory` 0.32.6 scored above the supplied BM25 ranking on average across five Korean tasks and
below it on both English suites. For English queries against Korean documents, try a second search
with the Korean wording from the source.

<a id="quality"></a>
## Do relevant documents rank near the top?

We ran 2,377 queries across 20 public tasks. nDCG@10 rewards relevant documents near the top of the
first ten results. Scores are out of 100 and each task has equal weight within a suite.

| Dataset         | Tasks | Queries | Memory |  BM25 | Dense |
| --------------- | ----: | ------: | -----: | ----: | ----: |
| NanoMTEB-Korean |     5 |     914 |  71.73 | 67.43 | 75.04 |
| NanoMIRACL (en) |     1 |     200 |  65.85 | 67.74 | 77.21 |
| NanoBEIR-en     |    13 |     649 |  54.75 | 57.34 | 61.05 |
| XPQA (en → ko)  |     1 |     614 |  16.80 |     — |     — |

The datasets supply the BM25 and dense (Harrier OSS v1 270M) rankings. The first three suites
restrict the document pools and relevance judgments using BM25 candidates. Compare scores within a
row. Results may differ on the full benchmarks or your project files. XPQA supplies no comparison
rankings. Across 614 English queries, 25.24% returned at least one relevant Korean document in the
top ten.

<a id="latency"></a>
## How does file count affect latency?

We copied the 167-byte file from the [first search example](../how-to/use-memory.md#write). Times
are in milliseconds.

| Files | Median search | 95th percentile search | Median show |
| ----: | ------------: | ---------------------: | ----------: |
|     1 |          2.39 |                   2.92 |        1.86 |
|   100 |          3.60 |                   4.20 |        3.28 |
| 1,000 |         17.32 |                  18.81 |       15.71 |

On Linux x86-64 with a Ryzen 7 PRO 8845HS, we warmed up each command once and timed 31 sequential
runs in fresh processes, including startup and output. These files were short and identical. Longer
documents or cold caches can change the timings.

<a id="reproduce"></a>
## Reproduce the measurements

Run the [evaluation script](https://github.com/huskyhoochu/polydeukes/blob/main/bench/memory/run.py)
from the repository root. It downloads pinned public datasets on first use. Two runs produced
identical retrieval tables.

```sh
cargo build --release -p pdks-memory
uv run bench/memory/run.py ./target/release/pdks-memory
```

For the separate latency test, keep the original in the example directory, add copies up to each
file count and time these commands.

```sh
pdks-memory search Markdown --limit 5
pdks-memory show notes/storage#local-files
```
