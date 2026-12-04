# How often does ss find the code?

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

## Reproduce the scorecard

With `ss` and `ssd` on the path, run this from the semantic-search checkout.

```sh
python3 ss/tests/data/rg_baseline.py quality
```

The command creates a temporary index, runs each labeled query once, and lists the misses. A passage counts when one returned result contains the full labeled line range in the expected file. A file counts if any of the eight passages comes from it. Each query contributes once. A different passage can still be useful, and the score says nothing about whether a chat model used the evidence correctly.

To evaluate another checkout, choose the questions and mark their answer-bearing source lines before running search. Pin the checkout revision so the labels keep their meaning. Each tab-separated row gives the query, relative file path, inclusive start-end lines, and category. For the ragd check, use the pinned source directory and `ss/tests/data/ragd_harness_queries.tsv`.

```sh
python3 ss/tests/data/rg_baseline.py quality /path/to/corpus /path/to/queries.tsv
```
