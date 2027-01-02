# Memory search benchmarks

**English** · [한국어](./memory-benchmarks.ko.md)

<a id="quality"></a> Memory 1.0 reads Markdown on every search. We compared its rankings with BM25
using nDCG@10, which rewards placing relevant documents near the top of the first ten results. The
maximum is 100.

| Benchmark (nDCG@10) |    Memory |  BM25 |
| ------------------- | --------: | ----: |
| NanoBEIR-en mean    | **57.47** | 57.34 |
| NanoMIRACL English  | **69.25** | 67.74 |
| Korean mean         | **71.73** | 67.43 |

Each task contributes equally to its suite mean. The datasets supply BM25 rankings and use BM25
candidates to limit the documents and relevance judgments available for evaluation. Compare scores
within each row.

<a id="english"></a>
## English documents and English queries

Memory matches inflected forms, so searching for `policies` also finds `policy`. It uses the higher
of two BM25 scores, one for the original spelling and one for the stem. It also counts words in the
file name and adds a small contribution from the whole document to each section’s score.

We ran 200 English queries on NanoMIRACL and 649 across the 13 NanoBEIR-en tasks listed below it.

Memory scored higher than BM25 on NanoMIRACL and on 7 of the 13 NanoBEIR-en tasks. It led by 1.51
points on NanoMIRACL, and the NanoBEIR-en means are close.

| Task             |    Memory |      BM25 |
| ---------------- | --------: | --------: |
| NanoMIRACL       | **69.25** |     67.74 |
| ArguAna          |     42.91 | **46.50** |
| ClimateFEVER     |     29.61 | **32.66** |
| DBPedia          |     62.94 | **63.74** |
| FEVER            |     80.51 | **81.43** |
| FiQA2018         | **44.11** |     42.11 |
| HotpotQA         | **83.62** |     82.70 |
| MSMARCO          | **54.92** |     52.17 |
| NFCorpus         | **33.11** |     33.03 |
| NQ               | **56.46** |     51.40 |
| QuoraRetrieval   |     84.10 | **87.45** |
| SCIDOCS          |     32.10 | **32.94** |
| SciFact          | **74.27** |     72.82 |
| Touche2020       | **68.41** |     66.48 |
| NanoBEIR-en mean | **57.47** |     57.34 |

<a id="korean"></a>
## Korean documents and Korean queries

Korean ranking uses none of the English scoring steps above. We evaluated 914 queries across five
NanoMTEB-Korean tasks.

Memory scored higher than BM25 on 3 tasks and 4.30 points higher on average.

| Task           |    Memory |      BM25 |
| -------------- | --------: | --------: |
| autorag        | **93.65** |     90.53 |
| ko_strategy_qa | **58.56** |     47.40 |
| lawir_ko       |     49.23 | **52.32** |
| miracl_ko      | **61.16** |     50.69 |
| squad_kor_v1   |     96.02 | **96.18** |
| Korean mean    | **71.73** |     67.43 |

<a id="mixed"></a>
## English and Korean documents in one collection

We combined 10,000 English and 10,000 Korean MIRACL documents, then repeated the same 200 queries
per language. Both columns show Memory scores.

| Queries | Single language, 10k | Mixed, 20k |
| ------- | -------------------: | ---------: |
| English |            **69.25** |      65.25 |
| Korean  |                61.16 |  **61.22** |

Adding Korean documents lowered the English score by 4.00 points and left the Korean score almost
unchanged.

<a id="cross-language"></a>
### English queries against Korean documents

On XPQA, Memory scored 16.95 nDCG@10 for 614 English queries against 889 Korean documents. The share
of queries with a relevant document in the top ten was 25.41%. Try searching with the Korean wording
from the source too.

<a id="latency"></a>
## How does file count affect latency?

We copied the 167-byte file from the [first search example](../how-to/use-memory.md#write). Times
are in milliseconds.

| Files | Median search | 95th percentile search | Median show |
| ----: | ------------: | ---------------------: | ----------: |
|     1 |          2.32 |                   2.50 |        1.73 |
|   100 |          3.27 |                   3.59 |        2.11 |
| 1,000 |          8.26 |                   9.16 |        6.42 |

On Linux x86-64 with a Ryzen 7 PRO 8845HS, we warmed up each command once and timed 31 sequential
runs in fresh processes, including startup and output. These files were short and identical. Longer
documents or cold caches can change the timings.

| Project    | Markdown files | Median search (ms) |
| ---------- | -------------: | -----------------: |
| Polydeukes |            577 |                 56 |
| Backstage  |            450 |                 25 |
| Rust RFCs  |            651 |                 53 |

<a id="projects"></a>
## Search across project documentation

A top-5 hit means at least one of the first five results was a section marked relevant in advance.
**MRR@20** averages the reciprocal rank of the first relevant section, counting zero if none appears
in the first 20 results. **Recall@20** averages the fraction of each question’s relevant sections
found in the first 20 results.

| Question set                                       |  Questions | Top-5 hits | MRR@20 | Recall@20 |
| -------------------------------------------------- | ---------: | ---------: | -----: | --------: |
| Backstage and Rust RFCs                            | 28 English |         25 |  0.721 |     80.1% |
| Same projects, second set                          | 32 English |         24 |  0.476 |     74.5% |
| Electron docs and Kubernetes enhancement proposals | 40 English |         38 |  0.811 |     96.2% |
| Polydeukes (mostly Korean documents)               | 11 English |          3 |  0.135 |     29.2% |
| Polydeukes                                         |  29 Korean |         24 |  0.501 |     56.3% |

In the Electron and Kubernetes documents, 38 of 40 questions had a relevant section in the top five.
English questions over Korean documents reached 3 of 11. Search Korean documents in Korean when you
can.

The collections are
[Backstage](https://github.com/backstage/backstage/tree/43e352aa5b2c1f5d739f8267389602fca1ecaf2c/docs),
[Rust RFCs](https://github.com/rust-lang/rfcs/tree/51783df9a76c355de7ceebeae101cba47f8ca463/text),
[Electron](https://github.com/electron/electron/tree/54b8578b4db6f629df14f2ee884235863ef710c8/docs),
[Kubernetes enhancement proposals](https://github.com/kubernetes/enhancements/tree/f14d7a29aef265cbe175e3fc7108366015163004/keps)
and Polydeukes' internal documents. We first ran the Electron and Kubernetes questions after
settling the search method, and used the others while refining it.

<a id="roadmap"></a>
## Search roadmap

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
from the repository root. It downloads pinned public datasets on first use.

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
