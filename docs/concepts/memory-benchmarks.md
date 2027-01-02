# Memory search benchmarks

**English** · [한국어](./memory-benchmarks.ko.md)

<a id="quality"></a> We measured how well `pdks-memory` 0.33.0 ranks relevant documents in the first
ten results. **Bold cells mark the highest score in each row.** Higher nDCG@10 is better, up to 100.

Memory reads Markdown on each query. We compare it with **BM25**, another lexical search method.
Scores measure ranking quality alone.

<a id="english"></a>
## English documents and English queries

We tested 200 NanoMIRACL queries and 649 queries across 13 NanoBEIR-en tasks. Memory trailed BM25 on
both suites. The 13 rows after NanoMIRACL make up NanoBEIR-en.

| Task             |    Memory |      BM25 |
| ---------------- | --------: | --------: |
| NanoMIRACL       |     65.85 | **67.74** |
| ArguAna          |     41.81 | **46.50** |
| ClimateFEVER     |     28.23 | **32.66** |
| DBPedia          |     58.87 | **63.74** |
| FEVER            |     80.52 | **81.43** |
| FiQA2018         |     36.42 | **42.11** |
| HotpotQA         |     81.62 | **82.70** |
| MSMARCO          |     48.92 | **52.17** |
| NFCorpus         |     31.43 | **33.03** |
| NQ               | **52.02** |     51.40 |
| QuoraRetrieval   |     80.29 | **87.45** |
| SCIDOCS          |     32.76 | **32.94** |
| SciFact          |     70.68 | **72.82** |
| Touche2020       | **68.15** |     66.48 |
| NanoBEIR-en mean |     54.75 | **57.34** |

<a id="korean"></a>
## Korean documents and Korean queries

Across 914 queries on five NanoMTEB-Korean tasks, Memory beat BM25 on three tasks and scored 4.30
points higher on average.

| Task           |    Memory |      BM25 |
| -------------- | --------: | --------: |
| autorag        | **93.65** |     90.53 |
| ko_strategy_qa | **58.56** |     47.40 |
| lawir_ko       |     49.23 | **52.32** |
| miracl_ko      | **61.16** |     50.69 |
| squad_kor_v1   |     96.02 | **96.18** |
| Korean mean    | **71.73** |     67.43 |

Each task has equal weight in its suite mean. The datasets supply BM25 rankings and use BM25
candidates to restrict document pools and relevance judgments. Compare scores within a row.

<a id="mixed"></a>
## English and Korean documents in one collection

We combined 10,000 English and 10,000 Korean MIRACL documents, then repeated the same 200 queries
per language. Both columns show Memory scores.

| Queries | Single language, 10k | Mixed, 20k |
| ------- | -------------------: | ---------: |
| English |            **65.85** |      60.53 |
| Korean  |                61.16 |  **61.22** |

English dropped 5.32 points. Korean differed by 0.06. Both collection size and language mix changed.
Only the original language has relevance labels, so even useful results in the other language
receive no credit.

<a id="cross-language"></a>
### English queries against Korean documents

On XPQA, 614 English queries against 889 Korean documents scored 16.80 nDCG@10. Only 25.24% of
queries returned a relevant document in the top ten. Try searching with the Korean wording from the
source too.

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

<a id="roadmap"></a>
## Search roadmap

**Before 1.0 we are working on English word matching.** A search for `study` should find `studies`
while keeping `parse_entry` distinct from `parse_entries`. We will test word boundaries and stemming
on English, Korean and mixed collections and publish regressions alongside gains.

**After 1.0 we will support optional hybrid search that combines lexical and vector rankings.** The
goal is to rank relevant documents higher even when the wording differs. For example, “Why do I keep
getting logged out?” should surface a decision titled “Shorter session expiry.”

On 13 of the 19 English and Korean tasks above, the supplied vector rankings from
[Harrier OSS v1 270M](https://huggingface.co/microsoft/harrier-oss-v1-270m) scored higher on nDCG@10
than both Memory and BM25. Memory does not yet support vector search.

The default installation will continue to work without embeddings. To improve benchmark scores, we
will compare hybrid search with lexical and vector search individually on the same queries. We will
also report initial indexing time, single-document update time, disk and memory use, and query
latency.

<a id="reproduce"></a>
## Reproduce the measurements

Run the [evaluation script](https://github.com/huskyhoochu/polydeukes/blob/main/bench/memory/run.py)
from the repository root. It downloads pinned public datasets on first use. Two runs produced
identical retrieval tables.

```sh
cargo build --release -p pdks-memory
uv run bench/memory/run.py ./target/release/pdks-memory
uv run bench/memory/run.py ./target/release/pdks-memory --mixed
```

For the separate latency test, keep the original in the example directory, add copies up to each
file count and time these commands.

```sh
pdks-memory search Markdown --limit 5
pdks-memory show notes/storage#local-files
```
