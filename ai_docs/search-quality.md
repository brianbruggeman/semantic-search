# How often does ss find the answer-bearing passage?

The primary measure is **passage hit@8**, the fraction of questions for which at least one of the first eight passages contains the labeled answer. Eight is the default number of hits ragd chat requests from its workspace search tool.

Choose the bucket by where the answer lives. “Who agreed to collect the paper?” belongs to **chat** when the evidence is a speaker's message. “Where does the Glass Annex keep its threshold wedge?” belongs to **Obsidian** when the evidence is a vault note. A question about how chat permissions work belongs to **code** when the evidence is an implementation.

| Bucket and workload | Indexed passages | Questions | In first 8 | Passage first | In first 3 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Chat · timestamped conversations | 11 | 6 | 6/6 | 6/6 | 6/6 |
| Obsidian · Markdown vault | 11 | 6 | 6/6 | 4/6 | 6/6 |
| Code · frozen ss source | 329 | 44 | 37/44 | 18/44 | 28/44 |
| Code · ragd harness source, separate checkout | 1,304 | 6 | 2/6 | 0/6 | 2/6 |

Chat and Obsidian use fictional starter datasets of ten files each. The conversations include commitments and superseded decisions. The notes include aliases, headings and wikilinks. Each corpus has only eleven passages, so a top-eight hit is an easy target. Use representative archives to estimate quality on a real chat history or vault. The ragd row is measured with the separate checkout described below.

## Code benchmark

On 44 labeled searches of a frozen Rust codebase, ss returned the answer-bearing passage first **18 times (41%)** and within the first eight results **37 times (84%)**. The right file appeared in those eight results for **all 44 searches**.

| Questions | Passage first | In first 3 | In first 5 | In first 8 | Right file in first 8 passages |
| --- | ---: | ---: | ---: | ---: | ---: |
| Natural-language description (34) | 14 | 21 | 26 | 28 | 34 |
| Identifier lookup (10) | 4 | 7 | 9 | 9 | 10 |

For example, a search for how the registry is saved atomically returned the right file first. The labeled implementation was the twelfth passage. A caller reading eight results would still need to open the file.

These counts come from the installed hybrid search with BGE-small-en-v1.5 on CPU, a 256-token embedding window, and 329 indexed passages across 26 files. In a separate timing run on an Apple M1 Max with the same corpus, 132 warm CLI requests for ten results took 15 ms at the median and 17 ms at the 95th percentile. Building the index took 9.7 seconds.

## A check on ragd questions

With the same search configuration, **two of six** questions about ragd chat returned the labeled implementation in the first eight results. Four returned the right file. None put the labeled implementation first. The hits covered approval timeouts and subscribing to a running chat. The misses included first-token timing and combining a correction with an unfinished prompt.

The six questions and their expected lines were recorded before retrieval. This small check searched 1,304 passages in the 60 files under `harness.ragd.ai/ragd_harness/src` at ragd commit `1c2d6f8f`. Both the scope and the questions differ from the 44-question benchmark.

## Can ragd memory put more answers in the first eight passages?

On the frozen ss codebase, ragd's memory reranker gained one passage and lost none at eight. The named-pipe hashing implementation moved from twelfth to third. First-place hits fell from 18 to 17. On the ragd harness, the first 34 ss candidates contained only two of the six labeled passages. Both already ranked in the first eight.

| Top-eight passage hits | Chat (6) | Obsidian (6) | ss code (44) | ragd harness (6) |
| --- | ---: | ---: | ---: | ---: |
| ss | 6 | 6 | 37 | 2 |
| ss candidates + memory reranker | 6 | 6 | 38 | 2 |
| ss candidates + session archive window score | 6 | 6 | 34 | 1 |
| ragd document index, best passage per file | 6 | 5 | 20 | 1 |
| ss and document rankings fused | 6 | 5 | 24 | 1 |
| Fused candidates + memory reranker | 6 | 5 | 25 | 1 |

The replay used the four datasets above, full passage text, and Rust from ragd commit `1c2d6f8f`. No chat model judged relevance. The bundled chat and vault questions were already at the top-eight ceiling. [Per-question ranks](../ss/tests/data/ragd-memory-replay.tsv)

- **Memory reranker.** Supply up to 34 results and their ss scores to `pool_local_idf_narrow`. It selects eight using 60% cosine similarity over query terms weighted by their rarity in this pool and 40% normalized incoming score. Ragd also uses this function to select older session turns. [Memory recall](https://github.com/slot-0/code.ragd.ai/blob/1c2d6f8f/daemon.ragd.ai/ragd_daemon_memory/src/recall.rs) and [session context](https://github.com/slot-0/code.ragd.ai/blob/1c2d6f8f/daemon.ragd.ai/ragd_daemon_memory/src/server/memory/chat_context.rs)
- **Archive window.** Apply the session archive's lexical relevance score to the same candidates. It weights distinct matching terms inside a 240-byte window. Ties keep ss order because workspace passages have no session record IDs. [Session archive](https://github.com/slot-0/code.ragd.ai/blob/1c2d6f8f/harness.ragd.ai/ragd_harness/src/backend/openai_http/session_archive.rs)
- **Document index.** Index every ss passage in ragd's SQLite lexical index, one document per file. Ask `search_documents_all_then_any` for up to 34 documents and use its best passage from each. For fusion, combine the document and ss lists by reciprocal rank with equal weight and a rank constant of 60, breaking ties by ss rank first. The final row reranks the first 34 fused candidates. Two runs against the same indexes reproduced the recorded ranks. The table uses freshly built indexes. In a separate check, rebuilding the identical 329 passages in place changed the standalone document score from 20/44 on the first build to 19/44 on the third. [Document search](https://github.com/slot-0/code.ragd.ai/blob/1c2d6f8f/core.ragd.ai/libs/ragd_store_sqlite/src/lexical.rs)

## Reproduce the scorecard

With `ss` and `ssd` on the path, run this from the semantic-search checkout.

```sh
python3 ss/tests/data/rg_baseline.py quality
```

The command runs the three bundled sources. Each dataset gets a temporary index and its own counts and misses. Pass `--bucket chat`, `--bucket obsidian`, or `--bucket code` to select a source. A passage counts when one returned result contains the full labeled line range in the expected file. A file counts if any of the eight passages comes from it. Each query contributes once. A different passage can still be useful, and the score says nothing about whether a chat model used the evidence correctly.

To evaluate another checkout, choose the questions and mark their answer-bearing source lines before running search. Pin the checkout revision so the labels keep their meaning. Each tab-separated row gives the query, relative file path, inclusive start-end lines, and category. For the ragd check, use the pinned source directory and `ss/tests/data/ragd_harness_queries.tsv`.

```sh
python3 ss/tests/data/rg_baseline.py quality /path/to/corpus /path/to/queries.tsv
```

To maintain local buckets, copy [the dataset manifest](../ss/tests/data/quality-buckets.tsv) and supply it with `--manifest /path/to/buckets.tsv`. Each row contains a bucket name, corpus directory and labels file, separated by tabs. Paths are relative to the manifest or absolute. Keep the labels outside the indexed corpus. Add a row to introduce a new source such as tickets, or repeat a bucket name for another workload. Each row gets its own report.
